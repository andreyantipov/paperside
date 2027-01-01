// Small files on the card as a whole, for ../../src/device/files.rs.
#include <HalStorage.h>
#include <Memory.h>

#include "paperside/util/RustText.h"

using paperside::text;

namespace {

// An app is the largest of them.
constexpr size_t MOST = 1024 * 1024;

}  // namespace

extern "C" {

bool ps_file_exists(const uint8_t* path, const size_t length) { return Storage.exists(text(path, length).c_str()); }

bool ps_read_file(const uint8_t* path, const size_t length, const PsOut out, void* context) {
  HalFile file;
  const std::string name = text(path, length);
  if (!Storage.exists(name.c_str()) || !Storage.openFileForRead("FILES", name, file)) return false;
  const size_t size = file.size();
  if (size > MOST) return false;
  const auto bytes = makeUniqueNoThrow<uint8_t[]>(size);
  if (!bytes || file.read(bytes.get(), size) != static_cast<int>(size)) return false;
  return out(context, bytes.get(), size);
}

bool ps_write_file(const uint8_t* path, const size_t length, const uint8_t* bytes, const size_t count) {
  const std::string name = text(path, length);
  const std::string part = name + ".part";
  {
    HalFile file;
    if (!Storage.openFileForWrite("FILES", part, file)) return false;
    const bool written = file.write(bytes, count) == count;
    if (!file.close() || !written) return false;
  }
  return Storage.replaceFile(part.c_str(), name.c_str());
}

}  // extern "C"
