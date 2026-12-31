#pragma once

#include <cstddef>
#include <cstdint>
#include <string>

// Text on its way between C++ and Rust, as in ../../src/device/mod.rs: UTF-8 with a length and no terminator.
struct PsText {
  const uint8_t* bytes;
  size_t length;
};

// Takes a text; `context` is what came along with this function.
using PsOut = bool (*)(void* context, const uint8_t* bytes, size_t length);

namespace paperside {

inline std::string text(const uint8_t* bytes, const size_t length) {
  return std::string(reinterpret_cast<const char*>(bytes), length);
}

inline const uint8_t* bytes(const std::string& value) { return reinterpret_cast<const uint8_t*>(value.data()); }

// Lives as long as the value.
inline PsText view(const std::string& value) { return {bytes(value), value.size()}; }

inline bool send(const PsOut out, void* context, const std::string& value) {
  return out(context, bytes(value), value.size());
}

}  // namespace paperside
