#include "DockActivity.h"

#include <GfxRenderer.h>

#include <utility>

#include "MappedInputManager.h"
#include "activities/ActivityManager.h"

using paperside::DockActivity;
using paperside::Surface;

// The other half of ../../src/device/dock.rs.
extern "C" {
void ps_dock_touch(void* host, size_t value);
void ps_dock_draw(void* host, const PsRect* area, uint8_t open);
}

namespace {

enum App : uint8_t { BOOKS, SYNC, SETTINGS_APP };

App appOf(const std::string_view screen) {
  if (screen == "Sync") return SYNC;
  // Its lists have names that begin with it.
  return screen.substr(0, 8) == "Settings" ? SETTINGS_APP : BOOKS;
}

}  // namespace

extern "C" {

void ps_open_app(const size_t app) {
  if (app == SYNC) return activityManager.goToFileTransfer();
  if (app == SETTINGS_APP) return activityManager.goToSettings();
  activityManager.goToLibrary();
}

void ps_close_dock(void* host) { static_cast<DockActivity&>(*static_cast<Surface*>(host)).close(); }

}  // extern "C"

namespace paperside {

DockActivity::DockActivity(GfxRenderer& renderer, MappedInputManager& mappedInput, const std::string_view under)
    : Screen(NAME, renderer, mappedInput), open(appOf(under)) {}

void DockActivity::onEnter() {
  Activity::onEnter();
  Screen::open();
}

void DockActivity::onExit() {
  closeRouting();
  Activity::onExit();
}

void DockActivity::loop() {
  using Button = MappedInputManager::Button;
  if (isStale) return finish();
  if (const auto value = tapped()) return ps_dock_touch(host(), *value);
  if (gesture() == Meaning::Close || mappedInput.wasReleased(Button::Back)) finish();
}

void DockActivity::draw(const PsRect& area) { ps_dock_draw(host(), &area, open); }

void DockActivity::render(RenderLock&&) {
  if (std::exchange(isPainted, true)) {
    isStale = true;
    return;
  }
  paint(true);
  renderer.displayBuffer(HalDisplay::FAST_REFRESH);
}

}  // namespace paperside
