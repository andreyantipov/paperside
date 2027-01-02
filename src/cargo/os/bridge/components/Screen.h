#pragma once

#include <HalDisplay.h>

#include <functional>
#include <string>

#include "Surface.h"
#include "activities/Activity.h"
#include "paperside/util/Gesture.h"

namespace paperside {

// What a screen in Rust gets, as `input` in ../../src/device/mod.rs reads it.
enum class Press : uint8_t { Tap, Next, Previous, Confirm, Back, Turn, Hold, Changed = 8, Menu = 10 };

// A screen of its own that is drawn in Rust.
class Screen : public Activity, public Surface {
 public:
  // For the functions that Rust calls. Instead of this screen comes an app that did not come with Picco.
  void openProgram(std::string id, int action);

 protected:
  Screen(const char* name, GfxRenderer& renderer, MappedInputManager& mappedInput)
      : Activity(name, renderer, mappedInput), Surface(renderer) {}

  void open() {
    openSurface();
    requestUpdate();
  }
  // Opens the keyboard if Rust has asked for a text by `ps_ask_text`, and gives back what was written. Returns whether
  // it has opened.
  bool write(std::function<void(const std::string&)> done);
  // What was asked for by a screen that is gone is not written any more.
  static void forgetQuestion();
  std::optional<size_t> tapped() { return Surface::tapped(mappedInput); }
  Meaning gesture() const { return meaningOf(mappedInput, renderer, placeOf(name)); }
  void show(const HalDisplay::RefreshMode refresh) {
    paint();
    renderer.displayBuffer(refresh);
  }
};

}  // namespace paperside
