#pragma once

#include <HalDisplay.h>

#include <optional>
#include <string>

#include "activities/Activity.h"
#include "components/UiAppHost.h"

struct PsRect {
  int16_t x, y, width, height;
};

namespace paperside {

// Lends CrossPoint's touch and FreeInkUI to a screen that is drawn in Rust, by ../../src/device/canvas.rs.
class Screen : public Activity, protected UiAppHost {
 public:
  // For the functions that the screen calls. `shown` is set only while it draws.
  UiScreen* shown = nullptr;
  // Draws the image of a cover. `slot` is its place on the screen.
  virtual bool cover(size_t slot, const std::string& path, const freeink::ui::Rect& area) { return false; }
  GfxRenderer& target() { return renderer; }

 protected:
  Screen(const char* name, GfxRenderer& renderer, MappedInputManager& mappedInput)
      : Activity(name, renderer, mappedInput), UiAppHost(renderer) {}

  // Draws below the clock.
  virtual void draw(const PsRect& area) = 0;
  // What Rust gets, and gives back with every call.
  void* host() { return this; }

  void open();
  // The value of what was tapped in this pass.
  std::optional<size_t> tapped();
  void show(HalDisplay::RefreshMode refresh);

 private:
  std::optional<size_t> touched;
};

}  // namespace paperside
