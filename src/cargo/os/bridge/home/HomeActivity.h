#pragma once

#include <array>
#include <string>

#include "components/HomeCoverCache.h"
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
  bool cover(size_t slot, const std::string& path, const freeink::ui::Rect& area) override;

 private:
  void draw(const PsRect& area) override;
  void send(uint8_t kind, size_t value = 0);

  void* home = nullptr;
  std::array<HomeCoverCache, 2> images;
  std::array<std::string, 2 * HomeCoverCache::MAX_COVERS> paths;
  bool cleanRefresh;
  ButtonNavigator buttons;
};

}  // namespace paperside
