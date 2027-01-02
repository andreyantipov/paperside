#pragma once

#include <optional>
#include <utility>

#include "paperside/components/Screen.h"
#include "util/ButtonNavigator.h"

namespace paperside {

// The first screen, which is `Desktop` of the crate `launcher`.
class HomeActivity final : public Screen {
 public:
  HomeActivity(GfxRenderer& renderer, MappedInputManager& mappedInput);

  void onEnter() override;
  void onExit() override;
  void loop() override;
  void render(RenderLock&&) override;
  bool isHomeActivity() const override { return true; }

 private:
  void draw(const PsRect& area) override;
  void send(Press press, size_t value = 0);
  bool carry();

  void* desktop = nullptr;
  bool isPainted = false;
  // Since a long touch, as long as the finger is there.
  bool isCarrying = false;
  bool hasMoved = false;
  std::optional<std::pair<int, int>> from;
  uint32_t today = 0;
  ButtonNavigator buttons;
};

}  // namespace paperside
