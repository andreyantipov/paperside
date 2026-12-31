#pragma once

#include "paperside/components/Screen.h"
#include "util/ButtonNavigator.h"

namespace paperside {

// The home screen, which is ../../src/home.rs.
class HomeActivity final : public Screen {
 public:
  HomeActivity(GfxRenderer& renderer, MappedInputManager& mappedInput, bool cleanFirstRefresh);

  void onEnter() override;
  void onExit() override;
  void loop() override;
  void render(RenderLock&&) override;
  bool isHomeActivity() const override { return true; }
  HomeCoverCache* covers() override { return &images; }

 private:
  void draw(const PsRect& area) override;
  void send(uint8_t kind, size_t value = 0);

  void* home = nullptr;
  HomeCoverCache images;
  bool cleanRefresh;
  ButtonNavigator buttons;
};

}  // namespace paperside
