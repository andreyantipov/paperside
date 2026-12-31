#pragma once

#include <optional>

#include "activities/Activity.h"
#include "components/HomeCoverCache.h"
#include "components/UiAppHost.h"
#include "util/ButtonNavigator.h"

namespace paperside {

// Lends CrossPoint's input, storage and FreeInkUI to the launcher, which is ../src/launcher.rs.
class LauncherActivity final : public Activity, private UiAppHost {
 public:
  LauncherActivity(GfxRenderer& renderer, MappedInputManager& mappedInput, bool cleanFirstRefresh);

  void onEnter() override;
  void onExit() override;
  void loop() override;
  void render(RenderLock&&) override;
  bool isHomeActivity() const override { return true; }

  // For the functions that the launcher calls. `screen` is set only while it draws.
  HomeCoverCache covers;
  UiScreen* screen = nullptr;
  GfxRenderer& target() { return renderer; }

 private:
  void send(uint8_t kind, size_t value = 0);

  void* launcher = nullptr;
  std::optional<size_t> touched;
  bool cleanRefresh;
  ButtonNavigator buttons;
};

}  // namespace paperside
