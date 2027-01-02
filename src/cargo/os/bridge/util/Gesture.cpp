#include "Gesture.h"

#include <GfxRenderer.h>

#include "MappedInputManager.h"
#include "paperside/components/Signs.h"
#include "paperside/home/ControlsActivity.h"
#include "paperside/home/MenuActivity.h"
#include "paperside/home/SystemActivity.h"

// The other half of ../../src/device/gesture.rs.
extern "C" uint8_t ps_meaning(uint8_t place, int32_t sx, int32_t sy, int32_t ex, int32_t ey, int32_t height,
                              int32_t mark);

namespace paperside {

Place placeOf(const std::string_view screen) {
  if (screen == "Home") return Place::Desktop;
  const bool hangs = screen == ControlsActivity::NAME || screen == SystemActivity::NAME ||
                     screen == MenuActivity::NAME;
  return hangs ? Place::Controls : Place::App;
}

Meaning meaningOf(const MappedInputManager& input, const GfxRenderer& renderer, const Place place) {
  int sx = 0;
  int sy = 0;
  int ex = 0;
  int ey = 0;
  if (!input.readSwipe(sx, sy, ex, ey)) return Meaning::Nothing;
  return static_cast<Meaning>(ps_meaning(static_cast<uint8_t>(place), sx, sy, ex, ey,
                                         renderer.getScreenHeight(), signs::reach()));
}

}  // namespace paperside
