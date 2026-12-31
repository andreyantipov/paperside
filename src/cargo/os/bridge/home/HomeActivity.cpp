#include "HomeActivity.h"

#include <Epub.h>
#include <FsHelpers.h>
#include <HalStorage.h>
#include <LibraryBuilder.h>
#include <LibraryIndexFile.h>
#include <Logging.h>
#include <Memory.h>
#include <Xtc.h>

#include <memory>
#include <string>
#include <utility>
#include <vector>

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
using PsEachBook = bool (*)(void* context, int32_t row, const uint8_t* path, size_t pathLength, const uint8_t* title,
                            size_t titleLength, const uint8_t* author, size_t authorLength);
void* ps_home_new(void* host);
void ps_home_free(void* home);
bool ps_home_input(const void* home, void* host, uint8_t kind, size_t value);
bool ps_home_idle(const void* home, void* host);
void ps_home_draw(const void* home, void* host, const PsRect* area);
}

namespace {

enum Input : uint8_t { TAP, NEXT, PREVIOUS, CONFIRM, BACK, TURN };

bool send(const PsEachBook each, void* context, const int32_t row, const std::string& path, const std::string& title,
          const std::string& author) {
  return each(context, row, bytes(path), path.size(), bytes(title), title.size(), bytes(author), author.size());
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

constexpr uint16_t NO_ROW = 0xFFFF;

struct Library {
  library::LibraryIndexFile index;
  library::ClixRecord record;
};

bool buildLibrary(library::BuildStats& stats) {
  RenderLock lock;
  return library::buildLibraryIndex("/", stats, SETTINGS.libraryUseMetadata != 0);
}

std::unique_ptr<Library> openLibrary() {
  // Too large for the stack.
  auto library = makeUniqueNoThrow<Library>();
  if (!library || library->index.open(library::libraryIndexPath())) return library;
  library->index.close();
  library::BuildStats stats;
  if (buildLibrary(stats) && library->index.open(library::libraryIndexPath())) return library;
  LOG_ERR("HOME", "The library cannot be read");
  return nullptr;
}

}  // namespace

extern "C" {

void ps_recent_books(const PsEachBook each, void* context) {
  std::vector<const RecentBook*> books;
  std::vector<library::BookIdentity> identities;
  for (const auto& book : RECENT_BOOKS.getBooks()) {
    if (RecentBooksStore::isMissing(book) || books.size() == library::LibraryIndexFile::MAX_IDENTITY_LOOKUPS) continue;
    books.push_back(&book);
    identities.push_back({library::clixPathHash(book.path.data(), book.path.size()), 0});
  }
  std::vector<uint16_t> rows(books.size(), NO_ROW);
  const auto library = openLibrary();
  if (library && !books.empty()) library->index.recentRowsFor(identities.data(), books.size(), rows.data());
  for (size_t at = 0; at < books.size(); ++at) {
    // The index counts from the oldest one.
    const int32_t row = rows[at] == NO_ROW ? -1 : library->index.bookCount() - 1 - rows[at];
    if (!send(each, context, row, books[at]->path, books[at]->title, books[at]->author)) return;
  }
}

size_t ps_count_books() {
  const auto library = openLibrary();
  return library ? library->index.bookCount() : 0;
}

void ps_library_books(const size_t first, const PsEachBook each, void* context) {
  const auto library = openLibrary();
  if (!library) return;
  auto& [index, record] = *library;
  std::string path;
  std::string title;
  std::string author;
  for (size_t row = first; row < index.bookCount(); ++row) {
    if (!index.readRecord(index.ordinalForRow(library::SortOrder::RecentDesc, row), record) ||
        !index.readPath(record, path) || (!index.readTitle(record, title) && !index.readName(record, title))) {
      LOG_ERR("HOME", "Book %u of the library cannot be read", static_cast<unsigned>(row));
      return;
    }
    author.clear();
    index.readAuthor(record, author);
    if (!send(each, context, static_cast<int32_t>(row), path, title, author)) return;
  }
}

bool ps_check_library() {
  static bool checked = false;
  if (std::exchange(checked, true)) return false;
  library::BuildStats stats;
  return buildLibrary(stats) && (stats.added != 0 || stats.removed != 0 || stats.renamed != 0);
}

int32_t ps_progress(const uint8_t* path, const size_t length) { return loadBookProgress(text(path, length)); }

bool ps_find_cover(const uint8_t* path, const size_t length, const int32_t height, const PsOut out, void* context) {
  return findCover(text(path, length), height, false, out, context);
}

bool ps_make_cover(const uint8_t* path, const size_t length, const int32_t height, const PsOut out, void* context) {
  return findCover(text(path, length), height, true, out, context);
}

uint8_t ps_sync() {
  if (!paperside::link.isOn()) return 0;
  return paperside::link.isConnected() ? 2 : 1;
}

void ps_set_sync(const bool on) { paperside::link.setOn(on); }

void ps_open_book(const uint8_t* path, const size_t length) { activityManager.goToReader(text(path, length)); }

void ps_open_place(const uint8_t place) {
  if (place == 0) activityManager.goToFileTransfer();
  if (place == 1) activityManager.goToSettings();
}

}  // extern "C"

namespace paperside {

HomeActivity::HomeActivity(GfxRenderer& renderer, MappedInputManager& mappedInput, const bool cleanFirstRefresh)
    // The emulator and CrossPoint's logs know the first screen by this name.
    : Screen("Home", renderer, mappedInput), images{HomeCoverCache(renderer), HomeCoverCache(renderer)}, cleanRefresh(cleanFirstRefresh) {}

void HomeActivity::onEnter() {
  Activity::onEnter();
  home = ps_home_new(host());
  for (auto& some : images) some.begin();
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
  const auto swipe = mappedInput.wasSwipe();
  if (swipe == MappedInputManager::SwipeDir::Left) return send(TURN, 1);
  if (swipe == MappedInputManager::SwipeDir::Right) return send(TURN, 0);
  if (const auto value = tapped()) return send(TAP, *value);
  if (mappedInput.wasReleased(MappedInputManager::Button::Confirm)) return send(CONFIRM);
  if (mappedInput.wasReleased(MappedInputManager::Button::Back)) return send(BACK);
  buttons.onNext([this] { send(NEXT); });
  buttons.onPrevious([this] { send(PREVIOUS); });
  if (routingReady() && ps_home_idle(home, host())) requestUpdate();
}

bool HomeActivity::cover(const size_t slot, const std::string& path, const freeink::ui::Rect& area) {
  constexpr size_t EACH = HomeCoverCache::MAX_COVERS;
  if (slot >= paths.size()) return false;
  auto& some = images[slot / EACH];
  // The cache only knows the place of an image, and another page has other books there.
  if (std::exchange(paths[slot], path) != path) some.invalidate(slot % EACH);
  return some.paint(area, slot % EACH, path);
}

void HomeActivity::draw(const PsRect& area) { ps_home_draw(home, host(), &area); }

void HomeActivity::render(RenderLock&&) {
  if (!home) return;
  for (auto& some : images) some.prepare();
  show(cleanRefresh ? HalDisplay::HALF_REFRESH : HalDisplay::FAST_REFRESH);
  cleanRefresh = false;
}

}  // namespace paperside
