#pragma once

#include "paperside/components/Screen.h"
#include "util/ButtonNavigator.h"

namespace paperside {

// What can be set on Picco itself, which is the crate `settings-app`.
class SettingsActivity final : public Screen {
 public:
  SettingsActivity(GfxRenderer& renderer, MappedInputManager& mappedInput)
      : Screen("PapersideSettings", renderer, mappedInput) {}

  void onEnter() override;
  void onExit() override;
  void loop() override;
  void render(RenderLock&&) override;

  // For the functions that Rust calls.
  void openPlace(uint8_t place);

 private:
  void* screen = nullptr;
  ButtonNavigator buttons;

  void draw(const PsRect& area) override;
  void send(Press press, size_t value = 0);
};

}  // namespace paperside
