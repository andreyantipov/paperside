#pragma once

#include <string>
#include <utility>

#include "paperside/components/Screen.h"

namespace paperside {

// The menu of the app that is on the screen. It hangs from the name of the app in the status bar. The app only says what
// is in it, and gets the line that was touched.
class MenuActivity final : public Screen {
 public:
  static constexpr const char* NAME = "Menu";

  MenuActivity(GfxRenderer& renderer, MappedInputManager& mappedInput, std::string menu)
      : Screen(NAME, renderer, mappedInput), menu(std::move(menu)) {}

  void onEnter() override;
  void onExit() override;
  void loop() override;
  void render(RenderLock&&) override;

 private:
  std::string menu;

  void draw(const PsRect& area) override;
};

}  // namespace paperside
