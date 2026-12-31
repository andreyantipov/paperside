#pragma once

#include "paperside/components/Screen.h"

namespace paperside {

// How an iPhone gets the app, which is ../../src/phone.rs.
class PhoneActivity final : public Screen {
 public:
  PhoneActivity(GfxRenderer& renderer, MappedInputManager& mappedInput) : Screen("Phone", renderer, mappedInput) {}

  void onEnter() override;
  void onExit() override;
  void loop() override;
  void render(RenderLock&&) override;

 private:
  void draw(const PsRect& area) override;

  void* phone = nullptr;
  uint32_t lastLook = 0;
};

}  // namespace paperside
