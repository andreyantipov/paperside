#pragma once

#include <atomic>
#include <string_view>

#include "paperside/components/Screen.h"

namespace paperside {

// The apps, over the screen that a swipe from the bottom was made on. It is the crate `launcher`.
class DockActivity final : public Screen {
 public:
  static constexpr const char* NAME = "Dock";

  DockActivity(GfxRenderer& renderer, MappedInputManager& mappedInput, std::string_view under);

  void onEnter() override;
  void onExit() override;
  void loop() override;
  void render(RenderLock&&) override;

  // For the functions that Rust calls.
  void close() { finish(); }

 private:
  void draw(const PsRect& area) override;

  // The app that it is over.
  uint8_t open;
  bool isPainted = false;
  // The controls were over it. Nobody draws the app below both again while the dock is there, so it goes as well.
  std::atomic<bool> isStale{false};
};

}  // namespace paperside
