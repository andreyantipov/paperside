#include "HomeActivity.h"

#include <GfxRenderer.h>

#include <utility>

#include "MappedInputManager.h"
#include "activities/ActivityManager.h"
#include "paperside/network/Link.h"

// The other half of ../../src/device/desktop.rs.
extern "C" {
void* ps_desktop_new(void* host);
void ps_desktop_free(void* desktop);
bool ps_desktop_input(const void* desktop, void* host, uint8_t kind, size_t value);
void ps_desktop_draw(const void* desktop, void* host, const PsRect* area);
// Of ../../src/device/clock.rs.
uint32_t ps_today();

void ps_open_app(const size_t app) {
  // In the order of `open_app` there.
  enum BuiltIn : uint8_t { BOOKS, SYNC, SETTINGS_APP };
  if (app == SYNC) return activityManager.goToFileTransfer();
  if (app == SETTINGS_APP) return activityManager.goToSettings();
  activityManager.goToLibrary();
}
}

namespace paperside {

// The emulator and CrossPoint's logs know the first screen by this name.
HomeActivity::HomeActivity(GfxRenderer& renderer, MappedInputManager& mappedInput)
    : Screen("Home", renderer, mappedInput) {}

void HomeActivity::onEnter() {
  Activity::onEnter();
  today = ps_today();
  desktop = ps_desktop_new(host());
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
  if (const auto value = tapped()) return send(wasHeld() ? Press::Hold : Press::Tap, *value);
  if (mappedInput.wasReleased(MappedInputManager::Button::Confirm)) return send(Press::Confirm);
  if (mappedInput.wasReleased(MappedInputManager::Button::Back)) return send(Press::Back);
  buttons.onNext([this] { send(Press::Next); });
  buttons.onPrevious([this] { send(Press::Previous); });
  // An icon can show which day it is.
  const bool isNextDay = ps_today() != today;
  today = ps_today();
  if (link.takeChange() != Link::Change::None || isNextDay) return send(Press::Changed);
  if (isStatusOld()) requestUpdate();
}

void HomeActivity::draw(const PsRect& area) { ps_desktop_draw(desktop, host(), &area); }

void HomeActivity::render(RenderLock&&) {
  if (!desktop) return;
  show(std::exchange(isPainted, true) ? HalDisplay::FAST_REFRESH : HalDisplay::HALF_REFRESH);
}

}  // namespace paperside
