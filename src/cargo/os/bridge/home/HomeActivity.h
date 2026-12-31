#pragma once

#include <optional>

#include "activities/Activity.h"
#include "components/HomeCoverCache.h"
#include "components/UiAppHost.h"
#include "util/ButtonNavigator.h"

namespace paperside {

// Lends CrossPoint's input, storage and FreeInkUI to the home screen, which is ../../src/home.rs.
class HomeActivity final : public Activity, private UiAppHost {
 public:
  HomeActivity(GfxRenderer& renderer, MappedInputManager& mappedInput, bool cleanFirstRefresh);

  void onEnter() override;
  void onExit() override;
  void loop() override;
  void render(RenderLock&&) override;
  bool isHomeActivity() const override { return true; }

  // For the functions that the home screen calls. `screen` is set only while it draws.
  HomeCoverCache covers;
  UiScreen* screen = nullptr;
  GfxRenderer& target() { return renderer; }

 private:
  void send(uint8_t kind, size_t value = 0);

  void* home = nullptr;
  std::optional<size_t> touched;
  bool cleanRefresh;
  ButtonNavigator buttons;
};

}  // namespace paperside
