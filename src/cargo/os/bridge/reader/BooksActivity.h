#pragma once

#include <array>
#include <string>

#include "components/HomeCoverCache.h"
#include "paperside/components/Screen.h"
#include "util/ButtonNavigator.h"

namespace paperside {

// The books on the card, which is `Library` of the crate `books-app`.
class BooksActivity final : public Screen {
 public:
  BooksActivity(GfxRenderer& renderer, MappedInputManager& mappedInput);

  void onEnter() override;
  void onExit() override;
  void loop() override;
  void render(RenderLock&&) override;
  bool cover(size_t slot, const std::string& path, const freeink::ui::Rect& area) override;

 private:
  void draw(const PsRect& area) override;
  void send(Press press, size_t value = 0);

  void* books = nullptr;
  std::array<HomeCoverCache, 2> images;
  std::array<std::string, 2 * HomeCoverCache::MAX_COVERS> paths;
  ButtonNavigator buttons;
};

}  // namespace paperside
