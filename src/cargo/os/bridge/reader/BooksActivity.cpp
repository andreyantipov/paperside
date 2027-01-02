#include "BooksActivity.h"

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

// The other half of ../../src/device/books.rs.
extern "C" {
using PsEachBook = bool (*)(void* context, const uint8_t* path, size_t pathLength, const uint8_t* title,
                            size_t titleLength, const uint8_t* author, size_t authorLength);
void* ps_books_new(void* host);
void ps_books_free(void* books);
bool ps_books_input(const void* books, void* host, uint8_t kind, size_t value);
bool ps_books_idle(const void* books, void* host);
void ps_books_draw(const void* books, void* host, const PsRect* area);
}

namespace {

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
    if (!Storage.openFileForRead("BOOKS", cover, image) || image.size() == 0) return false;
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
  LOG_ERR("BOOKS", "The library cannot be read");
  return nullptr;
}

}  // namespace

extern "C" {

void ps_latest_book(const PsEachBook each, void* context) {
  for (const auto& book : RECENT_BOOKS.getBooks()) {
    if (RecentBooksStore::isMissing(book)) continue;
    send(each, context, book.path, book.title, book.author);
    return;
  }
}

size_t ps_count_books() {
  const auto library = openLibrary();
  return library ? library->index.bookCount() : 0;
}

int32_t ps_row_of_book(const uint8_t* path, const size_t length) {
  const auto library = openLibrary();
  if (!library) return -1;
  auto& [index, record] = *library;
  const std::string name = text(path, length);
  const uint64_t wanted = library::clixPathHash(name.data(), name.size());
  HalFile file;
  const uint32_t size = Storage.openFileForRead("BOOKS", name.c_str(), file) ? file.fileSize() : 0;
  file.close();
  for (uint16_t row = 0; row < index.bookCount(); ++row) {
    uint64_t hash = 0;
    if (!index.readRecord(index.ordinalForRow(library::SortOrder::TitleAsc, row), record)) return -1;
    if (size != 0 && record.fileSize != size) continue;
    if (index.readPathHash(record, hash) && hash == wanted) return row;
  }
  return -1;
}

void ps_library_books(const size_t first, const PsEachBook each, void* context) {
  const auto library = openLibrary();
  if (!library) return;
  auto& [index, record] = *library;
  std::string path;
  std::string title;
  std::string author;
  for (size_t row = first; row < index.bookCount(); ++row) {
    if (!index.readRecord(index.ordinalForRow(library::SortOrder::TitleAsc, row), record) ||
        !index.readPath(record, path) || (!index.readTitle(record, title) && !index.readName(record, title))) {
      LOG_ERR("BOOKS", "Book %u of the library cannot be read", static_cast<unsigned>(row));
      return;
    }
    author.clear();
    index.readAuthor(record, author);
    if (!send(each, context, path, title, author)) return;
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

bool ps_is_list() { return SETTINGS.libraryAsList != 0; }

void ps_set_list(const bool isList) {
  SETTINGS.libraryAsList = isList;
  SETTINGS.saveToFile();
}

void ps_open_book(const uint8_t* path, const size_t length) { activityManager.goToReader(text(path, length)); }

void ps_connect_phone() {
  paperside::link.setOn(true);
  activityManager.goToFileTransfer();
}

void ps_close_books() { activityManager.goHome(); }

}  // extern "C"

namespace paperside {

BooksActivity::BooksActivity(GfxRenderer& renderer, MappedInputManager& mappedInput)
    : Screen("Books", renderer, mappedInput), images{HomeCoverCache(renderer), HomeCoverCache(renderer)} {}

void BooksActivity::onEnter() {
  Activity::onEnter();
  books = ps_books_new(host());
  for (auto& some : images) some.begin();
  open();
}

void BooksActivity::onExit() {
  Activity::onExit();
  closeRouting();
  ps_books_free(std::exchange(books, nullptr));
}

void BooksActivity::send(const Press press, const size_t value) {
  if (ps_books_input(books, host(), static_cast<uint8_t>(press), value)) requestUpdate();
}

void BooksActivity::loop() {
  if (const auto line = signs::takeChosen()) return send(Press::Menu, *line);
  const auto meant = gesture();
  if (meant == Meaning::Next) return send(Press::Turn, 1);
  if (meant == Meaning::Previous) return send(Press::Turn, 0);
  if (const auto value = tapped()) return send(wasHeld() ? Press::Hold : Press::Tap, *value);
  if (mappedInput.wasReleased(MappedInputManager::Button::Confirm)) return send(Press::Confirm);
  if (mappedInput.wasReleased(MappedInputManager::Button::Back)) return send(Press::Back);
  buttons.onNext([this] { send(Press::Next); });
  buttons.onPrevious([this] { send(Press::Previous); });
  if (isStatusOld() || (routingReady() && ps_books_idle(books, host()))) requestUpdate();
}

bool BooksActivity::cover(const size_t slot, const std::string& path, const freeink::ui::Rect& area) {
  constexpr size_t EACH = HomeCoverCache::MAX_COVERS;
  if (slot >= paths.size()) return false;
  auto& some = images[slot / EACH];
  // The cache only knows the place of an image, and another page has other books there.
  if (std::exchange(paths[slot], path) != path) some.invalidate(slot % EACH);
  return some.paint(area, slot % EACH, path);
}

void BooksActivity::draw(const PsRect& area) { ps_books_draw(books, host(), &area); }

void BooksActivity::render(RenderLock&&) {
  if (!books) return;
  for (auto& some : images) some.prepare();
  show(HalDisplay::FAST_REFRESH);
}

}  // namespace paperside
