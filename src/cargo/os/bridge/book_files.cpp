#include "book_files.h"

#include <Epub.h>
#include <FsHelpers.h>
#include <HalStorage.h>
#include <LibraryBuilder.h>
#include <Logging.h>
#include <Xtc.h>

#include <vector>

#include "ClippingStore.h"
#include "CrossPointState.h"
#include "RecentBooksStore.h"
#include "util/BookCacheUtils.h"
#include "util/BookmarkUtil.h"
#include "util/TaskWatchdog.h"

namespace {

constexpr const char* CACHE = "/.crosspoint";

bool isFolder(const std::string& path) {
  HalFile file = Storage.open(path.c_str());
  return file && file.isDirectory();
}

struct Child {
  std::string path;
  bool folder;
};

// One folder is open at a time, so a deep one takes no more memory than a flat one.
std::vector<Child> childrenOf(const std::string& path, const size_t most) {
  std::vector<Child> children;
  HalFile folder = Storage.open(path.c_str());
  char name[500];
  for (HalFile entry = folder.openNextFile(); entry && children.size() < most; entry = folder.openNextFile()) {
    resetTaskWatchdogIfSubscribed();
    entry.getName(name, sizeof(name));
    children.push_back({path + "/" + name, entry.isDirectory()});
  }
  return children;
}

// What the reader keeps about a book under a name made from its path.
struct Book {
  std::string path;
  std::string cache;
};

std::string cacheOf(const std::string& path) {
  if (FsHelpers::hasReflowableBookExtension(path)) return Epub::findCachePath(path, CACHE);
  if (FsHelpers::hasXtcExtension(path)) return Xtc(path, CACHE).getCachePath();
  return "";
}

std::vector<Book> booksIn(const std::string& path) {
  std::vector<Book> books;
  std::vector<Child> left = {{path, isFolder(path)}};
  while (!left.empty()) {
    const Child item = std::move(left.back());
    left.pop_back();
    if (item.folder) {
      for (Child& child : childrenOf(item.path, SIZE_MAX)) left.push_back(std::move(child));
    } else if (library::isLibraryBookFile(item.path)) {
      books.push_back({item.path, cacheOf(item.path)});
    }
  }
  return books;
}

void follow(const std::string& from, const std::string& to) {
  if (from.empty() || !Storage.exists(from.c_str())) return;
  if (Storage.exists(to.c_str()) || !Storage.rename(from.c_str(), to.c_str())) {
    LOG_ERR("FILES", "Left behind: %s", from.c_str());
  }
}

}  // namespace

namespace paperside {

bool renameItem(const std::string& from, const std::string& to) {
  const std::vector<Book> books = booksIn(from);
  if (!ClippingStore::moveBook(from, to)) return false;
  sleepImageChanged(from.c_str());
  sleepImageChanged(to.c_str());
  for (const Book& book : books) {
    resetTaskWatchdogIfSubscribed();
    const std::string path = to + book.path.substr(from.size());
    // Only the key: a folder from older firmware under this name belongs to another book.
    const std::string cache =
        FsHelpers::hasReflowableBookExtension(path) ? Epub::makeCachePath(path, CACHE, path) : cacheOf(path);
    follow(book.cache, cache);
    if (FsHelpers::hasReflowableBookExtension(path)) {
      follow(BookmarkUtil::getBookmarkPath(book.path), BookmarkUtil::getBookmarkPath(path));
    }
    RECENT_BOOKS.updatePath(book.path, path, book.cache, cache);
    if (APP_STATE.openEpubPath == book.path) {
      APP_STATE.openEpubPath = path;
      if (!APP_STATE.saveToFile()) LOG_ERR("FILES", "The open book was not saved");
    }
  }
  if (!books.empty()) library::markLibraryIndexDirty();
  return true;
}

bool removeItem(const std::string& path) {
  std::vector<Child> left = {{path, isFolder(path)}};
  while (!left.empty()) {
    resetTaskWatchdogIfSubscribed();
    const Child item = left.back();
    if (!item.folder) {
      if (!removeBookFile(item.path)) return false;
      left.pop_back();
      continue;
    }
    std::vector<Child> children = childrenOf(item.path, 32);
    if (children.empty()) {
      if (!Storage.rmdir(item.path.c_str())) return false;
      left.pop_back();
    }
    for (Child& child : children) left.push_back(std::move(child));
  }
  library::markLibraryIndexDirty();
  return true;
}

}  // namespace paperside
