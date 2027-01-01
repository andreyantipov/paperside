#include "ControlsActivity.h"

#include <BlePageTurner.h>
#include <GfxRenderer.h>
#include <HalFrontlight.h>
#include <HalTiltSensor.h>

#include <algorithm>
#include <utility>

#include "CrossPointSettings.h"
#include "MappedInputManager.h"
#include "activities/ActivityManager.h"
#include "util/SlideSwitch.h"

using paperside::ControlsActivity;
using paperside::Surface;
using Settings = CrossPointSettings;

// The other half of ../../src/device/controls.rs.
extern "C" {
bool ps_controls_touch(void* host, size_t value, int32_t along);
bool ps_controls_step(void* host, bool more);
void ps_controls_draw(void* host, const PsRect* area);
}

namespace {

enum Level : uint8_t { BRIGHTNESS, WARMTH };
enum Control : uint8_t { NIGHT, REFRESH, BLUETOOTH, LIGHT };

constexpr int NONE = -1;

/// The slide switch can turn the light on and off as well. It only counts when somebody moves it, so the last one wins.
void turnLight(const bool on) {
  Frontlight.setOn(on);
  SETTINGS.frontlightOn = on;
}

ControlsActivity& controlsOf(void* host) { return static_cast<ControlsActivity&>(*static_cast<Surface*>(host)); }

}  // namespace

extern "C" {

int32_t ps_level(const uint8_t level) {
  if (!Frontlight.present()) return NONE;
  if (level == WARMTH) return Frontlight.hasColorTemperature() ? Frontlight.warmth() : NONE;
  return Frontlight.isOn() ? Frontlight.brightness() : 0;
}

void ps_set_level(const uint8_t level, const uint8_t percent) {
  if (level == WARMTH) {
    Frontlight.setWarmth(percent);
    SETTINGS.frontlightWarmth = percent;
    return;
  }
  turnLight(percent > 0);
  // It comes back as bright as it was.
  if (percent == 0) return;
  SETTINGS.frontlightBrightness = percent;
  Frontlight.setBrightness(percent);
}

int32_t ps_control(const uint8_t control) {
  switch (control) {
    case NIGHT:
      return slideSwitchOwns(Settings::SLIDE_SWITCH_NIGHT_MODE) ? NONE : SETTINGS.screenInverted != 0;
    case LIGHT:
      return Frontlight.present() ? Frontlight.isOn() : NONE;
    case BLUETOOTH:
      return bleturner::status().compiledIn ? SETTINGS.ble.enabled != 0 : NONE;
    default:
      return 0;
  }
}

void ps_press_control(void* host, const uint8_t control) { controlsOf(host).press(control); }

uint8_t ps_side() { return SETTINGS.orientation; }

void ps_set_side(const uint8_t side) { SETTINGS.orientation = side; }

bool ps_can_feel() { return halTiltSensor.isAvailable(); }

bool ps_feel(float* pull) { return halTiltSensor.readGravity(pull[0], pull[1], pull[2]); }

// The book turns once it is in front again. Elsewhere nothing is seen of it.
void ps_controls_turned(void* host) {
  if (activityManager.isReaderActivity()) controlsOf(host).close();
}

void ps_close_controls(void* host) { controlsOf(host).close(); }

}  // extern "C"

namespace paperside {

void ControlsActivity::onEnter() {
  Activity::onEnter();
  // It takes a while to wake, and is asked as soon as somebody chooses that the text turns by itself.
  halTiltSensor.watchGravity(true);
  open();
}

void ControlsActivity::onExit() {
  closeRouting();
  // A book that turns by itself asks for it again.
  halTiltSensor.watchGravity(false);
  // The light is changed many times while a finger moves.
  SETTINGS.saveToFile();
  Activity::onExit();
}

void ControlsActivity::press(const uint8_t control) {
  if (control == NIGHT) {
    SETTINGS.screenInverted = !SETTINGS.screenInverted;
    needsCleanRefresh = true;
  } else if (control == REFRESH) {
    renderer.promoteNextRefresh(HalDisplay::FULL_REFRESH);
    finish();
  } else if (control == LIGHT) {
    turnLight(!Frontlight.isOn());
  } else if (control == BLUETOOTH) {
    SETTINGS.ble.enabled = !SETTINGS.ble.enabled;
    if (!SETTINGS.ble.enabled) bleturner::switchOff();
  }
}

void ControlsActivity::loop() {
  using Button = MappedInputManager::Button;
  const auto touch = routeTouch(mappedInput, false, true);
  if (touch) {
    isSliding = touch.event.dragPermille >= 0;
    if (ps_controls_touch(host(), touch.event.value, touch.event.dragPermille)) requestUpdate();
    return;
  }
  // A finger that lets go of a slider does not close anything.
  if (std::exchange(isSliding, false)) return;
  if (gesture() == Meaning::Close || mappedInput.wasReleased(Button::Back)) return finish();
  const auto step = [this](const bool more) {
    if (ps_controls_step(host(), more)) requestUpdate();
  };
  buttons.onPressAndContinuous({Button::Left}, [step] { step(false); });
  buttons.onPressAndContinuous({Button::Right}, [step] { step(true); });
}

void ControlsActivity::draw(const PsRect& area) { ps_controls_draw(host(), &area); }

void ControlsActivity::render(RenderLock&&) {
  paint(true);
  renderer.displayBuffer(std::exchange(needsCleanRefresh, false) ? HalDisplay::HALF_REFRESH : HalDisplay::FAST_REFRESH);
}

}  // namespace paperside
