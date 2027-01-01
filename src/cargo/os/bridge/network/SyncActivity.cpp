#include "SyncActivity.h"

#include <utility>

#include "Link.h"
#include "MappedInputManager.h"
#include "activities/ActivityManager.h"
#include "paperside/util/RustText.h"

// The other half of ../../src/device/sync_screen.rs.
extern "C" {
void* ps_sync_new(void* host);
void ps_sync_free(void* screen);
bool ps_sync_idle(const void* screen, void* host);
bool ps_sync_touch(const void* screen, void* host, size_t value);
void ps_sync_draw(const void* screen, void* host, const PsRect* area);

uint8_t ps_link() {
  if (!paperside::link.isOn()) return 0;
  if (paperside::link.isConnected()) return 3;
  return paperside::link.isOpen() && paperside::link.hasOwnNetwork() ? 2 : 1;
}

void ps_network_password(const PsOut out, void* context) {
  paperside::send(out, context, paperside::Link::networkPassword());
}

void ps_turn_sync(const bool on) { paperside::link.setOn(on); }

void ps_close_sync() { activityManager.goHome(); }
}

namespace paperside {

void SyncActivity::onEnter() {
  Activity::onEnter();
  link.invite(true);
  screen = ps_sync_new(host());
  open();
}

void SyncActivity::onExit() {
  Activity::onExit();
  link.invite(false);
  closeRouting();
  ps_sync_free(std::exchange(screen, nullptr));
}

void SyncActivity::loop() {
  using Button = MappedInputManager::Button;
  if (const auto value = tapped()) {
    if (ps_sync_touch(screen, host(), *value)) requestUpdate();
    return;
  }
  if (mappedInput.wasReleased(Button::Confirm) || mappedInput.wasReleased(Button::Back)) return ps_close_sync();
  if (millis() - lastLook < 500) return;
  lastLook = millis();
  // The codes are not on the screen once a phone is there.
  link.invite(!link.isConnected());
  if (ps_sync_idle(screen, host())) requestUpdate();
}

void SyncActivity::draw(const PsRect& area) { ps_sync_draw(screen, host(), &area); }

// The camera wants a clean picture.
void SyncActivity::render(RenderLock&&) {
  if (screen) show(HalDisplay::HALF_REFRESH);
}

}  // namespace paperside
