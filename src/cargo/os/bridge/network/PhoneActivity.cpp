#include "PhoneActivity.h"

#include <WiFi.h>

#include <utility>

#include "CrossPointSettings.h"
#include "Link.h"
#include "MappedInputManager.h"
#include "activities/ActivityManager.h"
#include "paperside/util/RustText.h"

// The other half of ../../src/device/phone.rs.
extern "C" {
void* ps_phone_new();
void ps_phone_free(void* phone);
bool ps_phone_idle(const void* phone);
void ps_phone_draw(const void* phone, void* host, const PsRect* area);

enum PsConnection : uint8_t { STARTING, WAITING, NEAR, JOINED, BLUETOOTH };

uint8_t ps_connection() {
  const auto& link = paperside::link;
  if (SETTINGS.ble.enabled) return BLUETOOTH;
  if (!link.isOpen()) return STARTING;
  if (WiFi.status() == WL_CONNECTED) return JOINED;
  if (!link.hasOwnNetwork()) return STARTING;
  return link.isPhoneNear() ? NEAR : WAITING;
}

void ps_network_password(const PsOut out, void* context) {
  paperside::send(out, context, paperside::Link::networkPassword());
}
}

namespace paperside {

void PhoneActivity::onEnter() {
  Activity::onEnter();
  phone = ps_phone_new();
  open();
}

void PhoneActivity::onExit() {
  Activity::onExit();
  closeRouting();
  ps_phone_free(std::exchange(phone, nullptr));
}

void PhoneActivity::loop() {
  using Button = MappedInputManager::Button;
  if (tapped() || mappedInput.wasReleased(Button::Confirm) || mappedInput.wasReleased(Button::Back)) {
    return activityManager.goHome();
  }
  if (millis() - lastLook < 500) return;
  lastLook = millis();
  if (ps_phone_idle(phone)) requestUpdate();
}

void PhoneActivity::draw(const PsRect& area) { ps_phone_draw(phone, host(), &area); }

// The camera wants a clean picture.
void PhoneActivity::render(RenderLock&&) {
  if (phone) show(HalDisplay::HALF_REFRESH);
}

}  // namespace paperside
