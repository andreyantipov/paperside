#include "PhoneActivity.h"

#include <utility>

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

bool ps_is_open() { return paperside::link.isOpen() && paperside::link.hasOwnNetwork(); }

void ps_network_password(const PsOut out, void* context) {
  paperside::send(out, context, paperside::Link::networkPassword());
}
}

namespace paperside {

void PhoneActivity::onEnter() {
  Activity::onEnter();
  link.invite(true);
  phone = ps_phone_new();
  open();
}

void PhoneActivity::onExit() {
  Activity::onExit();
  link.invite(false);
  closeRouting();
  ps_phone_free(std::exchange(phone, nullptr));
}

void PhoneActivity::loop() {
  using Button = MappedInputManager::Button;
  if (tapped() || mappedInput.wasReleased(Button::Confirm) || mappedInput.wasReleased(Button::Back)) {
    return activityManager.goHome();
  }
  // The app has come, so there is nothing left to do here.
  if (link.isInUse()) return activityManager.goHome();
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
