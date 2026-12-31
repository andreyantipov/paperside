#pragma once

#include <string>

namespace paperside {

// Renames a book or a folder of them. The place in each book, its bookmarks and its clippings stay with it.
bool renameItem(const std::string& from, const std::string& to);

// Removes a file, or a folder with everything in it. What was removed before a failure is gone.
bool removeItem(const std::string& path);

}  // namespace paperside
