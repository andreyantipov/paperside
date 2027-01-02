#include "MenuActivity.h"

#include "MappedInputManager.h"
#include "paperside/util/RustText.h"

// The other half of ../../src/device/system.rs.
extern "C" {
// Negative for a touch that only puts it away.
int32_t ps_menu_line(size_t value);
void ps_menu_draw(void* host, const PsRect* area, const uint8_t* menu, size_t length);
}

namespace paperside {

void MenuActivity::onEnter() {
  Activity::onEnter();
  signs::press(signs::Open::Name);
  signs::takeChosen();
  open();
}

void MenuActivity::onExit() {
  closeRouting();
  signs::press(signs::Open::Nothing);
  Activity::onExit();
}

void MenuActivity::loop() {
  if (const auto value = tapped()) {
    const int32_t line = ps_menu_line(*value);
    if (line >= 0) signs::choose(line);
    return finish();
  }
  // Also beside everything that can be touched, such as on the name again.
  int x = 0;
  int y = 0;
  const bool isBeside = routingReady() && mappedInput.wasScreenTapped(x, y);
  if (isBeside || gesture() == Meaning::Close || mappedInput.wasReleased(MappedInputManager::Button::Back)) finish();
}

void MenuActivity::draw(const PsRect& area) { ps_menu_draw(host(), &area, bytes(menu), menu.size()); }

void MenuActivity::render(RenderLock&&) {
  paint(true);
  renderer.displayBuffer(HalDisplay::FAST_REFRESH);
}

}  // namespace paperside
