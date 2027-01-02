#include "SystemActivity.h"

#include <GfxRenderer.h>

#include "MappedInputManager.h"
#include "activities/ActivityManager.h"
#include "paperside/util/Rest.h"

using paperside::Surface;
using paperside::SystemActivity;

namespace {

SystemActivity& systemOf(void* host) { return static_cast<SystemActivity&>(*static_cast<Surface*>(host)); }

}  // namespace

// The other half of ../../src/device/system.rs.
extern "C" {
void ps_system_touch(void* host, size_t value);
void ps_system_draw(void* host, const PsRect* area, bool asks);

void ps_ask_to_rest(void* host) { systemOf(host).ask(); }

void ps_rest(void* host, const bool isOff) {
  // What is below comes back first: it is what a sleeping screen can show.
  systemOf(host).close();
  paperside::rest::ask(isOff ? paperside::rest::Wish::Off : paperside::rest::Wish::Sleep);
}

void ps_close_system(void* host) { systemOf(host).close(); }
}

namespace paperside {

void SystemActivity::onEnter() {
  Activity::onEnter();
  signs::press(signs::Open::Mark);
  open();
}

void SystemActivity::onExit() {
  closeRouting();
  signs::press(signs::Open::Nothing);
  Activity::onExit();
}

void SystemActivity::loop() {
  if (const auto value = tapped()) return ps_system_touch(host(), *value);
  // Also beside everything that can be touched, such as on the mark again.
  int x = 0;
  int y = 0;
  const bool isBeside = routingReady() && mappedInput.wasScreenTapped(x, y);
  if (isBeside || gesture() == Meaning::Close || mappedInput.wasReleased(MappedInputManager::Button::Back)) finish();
}

void SystemActivity::ask() {
  {
    RenderLock lock;
    asks = true;
    signs::press(signs::Open::Nothing);
  }
  requestUpdate();
}

void SystemActivity::draw(const PsRect& area) { ps_system_draw(host(), &area, asks); }

void SystemActivity::render(RenderLock&&) {
  paint(!asks);
  renderer.displayBuffer(HalDisplay::FAST_REFRESH);
}

}  // namespace paperside
