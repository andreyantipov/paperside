#pragma once

#include <atomic>
#include <optional>
#include <string>

#include "Signs.h"
#include "components/UiAppHost.h"
#include "components/UITheme.h"

struct PsRect {
  int16_t x, y, width, height;
};

namespace paperside {

// Lends CrossPoint's touch and FreeInkUI to what is drawn in Rust, by ../../src/device/canvas.rs.
class Surface : protected UiAppHost {
 public:
  // The status bar is this high. CrossPoint puts it there on every screen, and as much is left below the signs as above.
  static constexpr int BAR = 2 * BaseTheme::HEADER_STATUS_TOP + BaseTheme::HEADER_STATUS_HEIGHT;

  // For the functions that Rust calls. `shown` is set only while it draws.
  UiScreen* shown = nullptr;
  // Whether a long touch means something on this screen. Elsewhere it is a touch like any other.
  std::atomic<bool> canHold{false};
  // Draws the image of a cover. `slot` is its place on the screen.
  virtual bool cover(size_t slot, const std::string& path, const freeink::ui::Rect& area) { return false; }
  GfxRenderer& target() { return gfx; }
  // In percent, as it is on the screen if that shows it, so that the app never says something else.
  static uint8_t battery();

 protected:
  explicit Surface(GfxRenderer& renderer) : UiAppHost(renderer), gfx(renderer) {}
  ~Surface();

  // The same as on every other screen, so the clock and the battery never move.
  void drawBar();

  // Draws below the clock.
  virtual void draw(const PsRect& area) = 0;
  // What Rust gets, and gives back with every call.
  void* host() { return this; }

  void openSurface();
  // The value of what was tapped in this pass.
  std::optional<size_t> tapped(const MappedInputManager& input);
  // Whether that was a long touch.
  bool wasHeld() const { return isHeld; }
  // Fills the screen, which is not shown yet. Only what is drawn covers what was there if this lies `over` it.
  void paint(bool over = false);
  // Whether the status bar would say something else now.
  bool isStatusOld() const;

 private:
  GfxRenderer& gfx;
  std::optional<size_t> touched;
  bool isHeld = false;
  std::atomic<uint8_t> shownSigns{0};
  std::atomic<bool> shownPower{false};
  std::atomic<uint32_t> shownAt{0};
};

}  // namespace paperside
