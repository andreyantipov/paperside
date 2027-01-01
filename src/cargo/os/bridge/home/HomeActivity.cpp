#include "HomeActivity.h"

#include <Epub.h>
#include <FsHelpers.h>
#include <HalStorage.h>
#include <LibraryBuilder.h>
#include <LibraryIndexFile.h>
#include <Logging.h>
#include <Memory.h>
#include <Xtc.h>

#include <string>
#include <utility>

#include "CrossPointSettings.h"
#include "MappedInputManager.h"
#include "RecentBooksStore.h"
#include "activities/ActivityManager.h"
#include "components/UITheme.h"
#include "paperside/network/Link.h"
#include "paperside/util/RustText.h"
#include "util/BookProgress.h"

using paperside::bytes;
using paperside::text;

// The other half of ../../src/device/home.rs.
extern "C" {
using PsEachBook = bool (*)(void* context, const uint8_t* path, size_t pathLength, const uint8_t* title,
                            size_t titleLength, const uint8_t* author, size_t authorLength);
void* ps_home_new(void* host);
void ps_home_free(void* home);
bool ps_home_input(const void* home, void* host, uint8_t kind, size_t value);
bool ps_home_idle(const void* home, void* host);
void ps_home_draw(const void* home, void* host, const PsRect* area);
}

namespace {

enum Input : uint8_t { TAP, NEXT, PREVIOUS, CONFIRM, BACK };

bool send(const PsEachBook each, void* context, const std::string& path, const std::string& title,
          const std::string& author) {
  return each(context, bytes(path), path.size(), bytes(title), title.size(), bytes(author), author.size());
}

// Passes on the file of a cover at this height, made from the book if `make` is set.
bool findCover(const std::string& path, const int height, const bool make, const PsOut out, void* context) {
  const int pixels = UITheme::coverThumbPixels(height);
  const auto find = [&](auto book, const auto& create) {
    if (!book) return false;
    const std::string cover = book->getThumbBmpPath(pixels);
    if (!Storage.exists(cover.c_str()) && !(make && create(*book))) return false;
    // An empty file marks a book without a cover.
    HalFile image;
    if (!Storage.openFileForRead("HOME", cover, image) || image.size() == 0) return false;
    return paperside::send(out, context, cover);
  };
  // The parsers are too large for the stack.
  if (FsHelpers::hasEpubExtension(path)) {
    return find(makeUniqueNoThrow<Epub>(path, "/.crosspoint"),
                [&](Epub& book) { return book.generateThumbBmpFromSource(pixels); });
  }
  if (FsHelpers::hasXtcExtension(path)) {
    return find(makeUniqueNoThrow<Xtc>(path, "/.crosspoint"),
                [&](Xtc& book) { return book.load() && book.generateThumbBmp(pixels); });
  }
  return false;
}

}  // namespace

extern "C" {

void ps_recent_books(const PsEachBook each, void* context) {
  for (const auto& book : RECENT_BOOKS.getBooks()) {
    if (!RecentBooksStore::isMissing(book) && !send(each, context, book.path, book.title, book.author)) return;
  }
}

void ps_library_books(const PsEachBook each, void* context) {
  struct Reader {
    library::LibraryIndexFile index;
    library::ClixRecord record;
  };
  auto reader = makeUniqueNoThrow<Reader>();
  if (!reader) return;
  auto& [index, record] = *reader;
  if (!index.open(library::libraryIndexPath())) {
    index.close();
    library::BuildStats stats;
    if (!library::buildLibraryIndex("/", stats, SETTINGS.libraryUseMetadata != 0) ||
        !index.open(library::libraryIndexPath())) {
      LOG_ERR("HOME", "The library cannot be read");
      return;
    }
  }
  std::string path;
  std::string title;
  std::string author;
  for (uint16_t row = 0; row < index.bookCount(); ++row) {
    if (!index.readRecord(index.ordinalForRow(library::SortOrder::RecentDesc, row), record) ||
        !index.readPath(record, path) || !Storage.exists(path.c_str()) ||
        (!index.readTitle(record, title) && !index.readName(record, title))) {
      continue;
    }
    author.clear();
    index.readAuthor(record, author);
    if (index.ioFailed() || !send(each, context, path, title, author)) return;
  }
}

int32_t ps_progress(const uint8_t* path, const size_t length) { return loadBookProgress(text(path, length)); }

bool ps_find_cover(const uint8_t* path, const size_t length, const int32_t height, const PsOut out, void* context) {
  return findCover(text(path, length), height, false, out, context);
}

bool ps_make_cover(void* host, const size_t slot, const uint8_t* path, const size_t length, const int32_t height,
                   const PsOut out, void* context) {
  if (!findCover(text(path, length), height, true, out, context)) return false;
  RenderLock lock;
  static_cast<paperside::Screen*>(host)->covers()->invalidate(slot);
  return true;
}

uint8_t ps_sync() {
  if (!paperside::link.isOn()) return 0;
  return paperside::link.isConnected() ? 2 : 1;
}

void ps_set_sync(const bool on) { paperside::link.setOn(on); }

void ps_open_book(const uint8_t* path, const size_t length) { activityManager.goToReader(text(path, length)); }

void ps_open_place(const uint8_t place) {
  if (place == 0) activityManager.goToLibrary();
  if (place == 1) activityManager.goToFileBrowser();
  if (place == 2) activityManager.goToFileTransfer();
  if (place == 3) activityManager.goToSettings();
}

}  // extern "C"

namespace paperside {

HomeActivity::HomeActivity(GfxRenderer& renderer, MappedInputManager& mappedInput, const bool cleanFirstRefresh)
    // The emulator and CrossPoint's logs know the first screen by this name.
    : Screen("Home", renderer, mappedInput), images(renderer), cleanRefresh(cleanFirstRefresh) {}

void HomeActivity::onEnter() {
  Activity::onEnter();
  home = ps_home_new(host());
  images.begin();
  open();
}

void HomeActivity::onExit() {
  Activity::onExit();
  closeRouting();
  ps_home_free(std::exchange(home, nullptr));
}

void HomeActivity::send(const uint8_t kind, const size_t value) {
  if (ps_home_input(home, host(), kind, value)) requestUpdate();
}

void HomeActivity::loop() {
  if (const auto value = tapped()) return send(TAP, *value);
  if (mappedInput.wasReleased(MappedInputManager::Button::Confirm)) return send(CONFIRM);
  if (mappedInput.wasReleased(MappedInputManager::Button::Back)) return send(BACK);
  buttons.onNext([this] { send(NEXT); });
  buttons.onPrevious([this] { send(PREVIOUS); });
  if (routingReady() && ps_home_idle(home, host())) requestUpdate();
}

void HomeActivity::draw(const PsRect& area) { ps_home_draw(home, host(), &area); }

void HomeActivity::render(RenderLock&&) {
  if (!home) return;
  images.prepare();
  show(cleanRefresh ? HalDisplay::HALF_REFRESH : HalDisplay::FAST_REFRESH);
  cleanRefresh = false;
}

}  // namespace paperside
