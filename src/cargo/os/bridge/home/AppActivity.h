#pragma once

#include <string>

#include "paperside/components/Screen.h"
#include "util/ButtonNavigator.h"

namespace paperside {

// An app that did not come with Picco. It runs in the crate `paperside-runtime`.
class AppActivity final : public Screen {
 public:
  AppActivity(GfxRenderer& renderer, MappedInputManager& mappedInput, std::string id, int action);

  void onEnter() override;
  void onExit() override;
  void loop() override;
  void render(RenderLock&&) override;

 private:
  void draw(const PsRect& area) override;
  void send(Press press, size_t value = 0);
  // Opens the keyboard.
  void write();

  const std::string id;
  const int action;
  void* program = nullptr;
  ButtonNavigator buttons;
};

}  // namespace paperside
