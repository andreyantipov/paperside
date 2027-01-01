#pragma once

#include <HalDisplay.h>

#include "Surface.h"
#include "activities/Activity.h"

namespace paperside {

// A screen of its own that is drawn in Rust.
class Screen : public Activity, public Surface {
 protected:
  Screen(const char* name, GfxRenderer& renderer, MappedInputManager& mappedInput)
      : Activity(name, renderer, mappedInput), Surface(renderer) {}

  void open() {
    openSurface();
    requestUpdate();
  }
  std::optional<size_t> tapped() { return Surface::tapped(mappedInput); }
  void show(const HalDisplay::RefreshMode refresh) {
    paint();
    renderer.displayBuffer(refresh);
  }
};

}  // namespace paperside
