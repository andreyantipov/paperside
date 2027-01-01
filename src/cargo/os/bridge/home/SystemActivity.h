#pragma once

#include "paperside/components/Screen.h"

namespace paperside {

// The menu of the mark in the status bar, which is the crate `launcher`.
class SystemActivity final : public Screen {
 public:
  static constexpr const char* NAME = "System";

  SystemActivity(GfxRenderer& renderer, MappedInputManager& mappedInput) : Screen(NAME, renderer, mappedInput) {}

  void onEnter() override;
  void onExit() override;
  void loop() override;
  void render(RenderLock&&) override;

  // For the functions that Rust calls.
  void close() { finish(); }
  void ask();

 private:
  // Whether to turn it off.
  bool asks = false;

  void draw(const PsRect& area) override;
};

}  // namespace paperside
