// What CrossPoint keeps about books, for ../../src/device/book_files.rs. What is done with it, and in which
// order, is in src/cargo/webserver/src/files.rs.
#include <Epub.h>
#include <FsHelpers.h>
#include <LibraryBuilder.h>
#include <Logging.h>
#include <Xtc.h>

#include "ClippingStore.h"
#include "CrossPointState.h"
#include "RecentBooksStore.h"
#include "paperside/util/RustText.h"
#include "util/BookCacheUtils.h"
#include "util/BookmarkUtil.h"
#include "util/TaskWatchdog.h"

using paperside::send;
using paperside::text;

namespace {

constexpr const char* CACHE = "/.crosspoint";

}  // namespace

extern "C" {

bool ps_is_book(const uint8_t* path, const size_t length) { return library::isLibraryBookFile(text(path, length)); }

bool ps_cache_of(const uint8_t* path, const size_t length, const PsOut out, void* context) {
  resetTaskWatchdogIfSubscribed();
  const std::string book = text(path, length);
  if (FsHelpers::hasReflowableBookExtension(book)) return send(out, context, Epub::findCachePath(book, CACHE));
  if (FsHelpers::hasXtcExtension(book)) return send(out, context, Xtc(book, CACHE).getCachePath());
  return false;
}

bool ps_new_cache_of(const uint8_t* path, const size_t length, const PsOut out, void* context) {
  const std::string book = text(path, length);
  // Only the key: a folder from older firmware under this name belongs to another book.
  if (FsHelpers::hasReflowableBookExtension(book)) return send(out, context, Epub::makeCachePath(book, CACHE, book));
  return ps_cache_of(path, length, out, context);
}

bool ps_bookmarks_of(const uint8_t* path, const size_t length, const PsOut out, void* context) {
  const std::string book = text(path, length);
  return FsHelpers::hasReflowableBookExtension(book) && send(out, context, BookmarkUtil::getBookmarkPath(book));
}

bool ps_rename_with_clippings(const uint8_t* from, const size_t fromLength, const uint8_t* to, const size_t toLength) {
  return ClippingStore::moveBook(text(from, fromLength), text(to, toLength));
}

bool ps_remove_file(const uint8_t* path, const size_t length) {
  resetTaskWatchdogIfSubscribed();
  return removeBookFile(text(path, length));
}

void ps_forget_cache(const uint8_t* path, const size_t length) { clearBookCache(text(path, length)); }

void ps_recent_book_moved(const PsText* from, const PsText* to, const PsText* oldCache, const PsText* newCache) {
  const auto read = [](const PsText* value) { return text(value->bytes, value->length); };
  RECENT_BOOKS.updatePath(read(from), read(to), read(oldCache), read(newCache));
}

void ps_last_book(const PsOut out, void* context) { send(out, context, APP_STATE.openEpubPath); }

void ps_set_last_book(const uint8_t* path, const size_t length) {
  APP_STATE.openEpubPath = text(path, length);
  if (!APP_STATE.saveToFile()) LOG_ERR("FILES", "The open book was not saved");
}

void ps_sleep_image_changed(const uint8_t* path, const size_t length) { sleepImageChanged(text(path, length).c_str()); }

void ps_library_changed() { library::markLibraryIndexDirty(); }

}  // extern "C"
