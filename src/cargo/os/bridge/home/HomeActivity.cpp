#include "HomeActivity.h"

#include <GfxRenderer.h>

#include <utility>

#include "MappedInputManager.h"

// The other half of ../../src/device/desktop.rs.
extern "C" {
void* ps_desktop_new();
void ps_desktop_free(void* desktop);
bool ps_desktop_input(const void* desktop, void* host, uint8_t kind, size_t value);
void ps_desktop_draw(const void* desktop, void* host, const PsRect* area);
}

namespace paperside {

// The emulator and CrossPoint's logs know the first screen by this name.
HomeActivity::HomeActivity(GfxRenderer& renderer, MappedInputManager& mappedInput)
    : Screen("Home", renderer, mappedInput) {}

void HomeActivity::onEnter() {
  Activity::onEnter();
  desktop = ps_desktop_new();
  open();
}

void HomeActivity::onExit() {
  Activity::onExit();
  closeRouting();
  ps_desktop_free(std::exchange(desktop, nullptr));
  // The dots would shine through what comes next.
  renderer.promoteNextRefresh(HalDisplay::HALF_REFRESH);
}

void HomeActivity::send(const Press press, const size_t value) {
  if (ps_desktop_input(desktop, host(), static_cast<uint8_t>(press), value)) requestUpdate();
}

void HomeActivity::loop() {
  if (const auto value = tapped()) return send(Press::Tap, *value);
  if (mappedInput.wasReleased(MappedInputManager::Button::Confirm)) return send(Press::Confirm);
  buttons.onNext([this] { send(Press::Next); });
  buttons.onPrevious([this] { send(Press::Previous); });
  if (isStatusOld()) requestUpdate();
}

void HomeActivity::draw(const PsRect& area) { ps_desktop_draw(desktop, host(), &area); }

void HomeActivity::render(RenderLock&&) {
  if (!desktop) return;
  show(std::exchange(isPainted, true) ? HalDisplay::FAST_REFRESH : HalDisplay::HALF_REFRESH);
}

}  // namespace paperside
