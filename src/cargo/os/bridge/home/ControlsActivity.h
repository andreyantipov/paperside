#pragma once

#include "paperside/components/Screen.h"
#include "util/ButtonNavigator.h"

namespace paperside {

// What comes down over every screen, which is the crate `launcher`.
class ControlsActivity final : public Screen {
 public:
  // CrossPoint knows it by this name, so that it does not open it twice.
  static constexpr const char* NAME = "FrontlightPanel";

  ControlsActivity(GfxRenderer& renderer, MappedInputManager& mappedInput)
      : Screen(NAME, renderer, mappedInput) {}

  void onEnter() override;
  void onExit() override;
  void loop() override;
  void render(RenderLock&&) override;

  // For the functions that Rust calls.
  void press(uint8_t control);
  void close() { finish(); }

 private:
  void draw(const PsRect& area) override;

  bool isSliding = false;
  // Every pixel is another one.
  bool needsCleanRefresh = false;
  ButtonNavigator buttons;
};

}  // namespace paperside
