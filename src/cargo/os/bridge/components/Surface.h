#pragma once

#include <optional>
#include <string>

#include "components/UiAppHost.h"

struct PsRect {
  int16_t x, y, width, height;
};

namespace paperside {

// Lends CrossPoint's touch and FreeInkUI to what is drawn in Rust, by ../../src/device/canvas.rs.
class Surface : protected UiAppHost {
 public:
  // For the functions that Rust calls. `shown` is set only while it draws.
  UiScreen* shown = nullptr;
  // Draws the image of a cover. `slot` is its place on the screen.
  virtual bool cover(size_t slot, const std::string& path, const freeink::ui::Rect& area) { return false; }
  GfxRenderer& target() { return gfx; }

 protected:
  explicit Surface(GfxRenderer& renderer) : UiAppHost(renderer), gfx(renderer) {}
  ~Surface() = default;

  // Draws below the clock.
  virtual void draw(const PsRect& area) = 0;
  // What Rust gets, and gives back with every call.
  void* host() { return this; }

  void openSurface();
  // The value of what was tapped in this pass.
  std::optional<size_t> tapped(const MappedInputManager& input);
  // Fills the whole screen, which is not shown yet.
  void paint();

 private:
  GfxRenderer& gfx;
  std::optional<size_t> touched;
};

}  // namespace paperside
