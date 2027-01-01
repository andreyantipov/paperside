#pragma once

#include "paperside/components/Screen.h"

namespace paperside {

// Whether a phone is there, and how one gets here, which is the crate `sync-app`.
class SyncActivity final : public Screen {
 public:
  SyncActivity(GfxRenderer& renderer, MappedInputManager& mappedInput) : Screen("Sync", renderer, mappedInput) {}

  void onEnter() override;
  void onExit() override;
  void loop() override;
  void render(RenderLock&&) override;

 private:
  void draw(const PsRect& area) override;
  void send(Press press, size_t value = 0);

  void* screen = nullptr;
  uint32_t lastLook = 0;
};

}  // namespace paperside
