#include "SettingsActivity.h"

#include <BlePageTurner.h>
#include <HalClock.h>
#include <HalFrontlight.h>
#include <Memory.h>
#include <WiFi.h>

#include <utility>

#include "CrossPointSettings.h"
#include "MappedInputManager.h"
#include "SdCardFontSystem.h"
#include "SilentRestart.h"
#include "activities/network/WifiSelectionActivity.h"
#include "activities/settings/BleSettingsActivity.h"
#include "activities/settings/ClockSettingsActivity.h"
#include "activities/settings/OtaUpdateActivity.h"
#include "activities/settings/TextSettingsActivity.h"

// The other half of ../../src/device/settings.rs.
extern "C" {
void* ps_settings_new(void* host);
void ps_settings_free(void* screen);
bool ps_settings_input(const void* screen, void* host, uint8_t kind, size_t value);
void ps_settings_draw(const void* screen, void* host, const PsRect* area);
}

namespace {

using Kept = uint8_t CrossPointSettings::*;

// In the order of `Setting` there.
constexpr Kept SETTINGS_KEPT[] = {
    &CrossPointSettings::sleepScreen,
    &CrossPointSettings::sleepTimeoutMinutes,
    &CrossPointSettings::refreshFrequency,
    &CrossPointSettings::frontlightRestoreOnWake,
    &CrossPointSettings::paragraphAlignment,
    &CrossPointSettings::hyphenationEnabled,
    &CrossPointSettings::embeddedStyle,
    &CrossPointSettings::imageRendering,
    &CrossPointSettings::sideButtonLayout,
    &CrossPointSettings::slideSwitchAction,
    &CrossPointSettings::shortPwrBtn,
};

// These are still screens of CrossPoint.
enum Place : uint8_t { FONTS, WIFI, REMOTE, CLOCK, UPDATE };

// Whoever brought the radio up for the list of networks leaves it on, and only a restart gives its memory back.
void leaveWifi() {
  SETTINGS.saveToFile();
  if (WiFi.getMode() == WIFI_MODE_NULL) return;
  WiFi.disconnect(false);
  delay(30);
  RenderLock lock;
  silentRestartToSettings();
}

}  // namespace

extern "C" {

int32_t ps_setting(const uint8_t setting) {
  const Kept kept = SETTINGS_KEPT[setting];
  if (kept == &CrossPointSettings::frontlightRestoreOnWake && !Frontlight.present()) return -1;
  return SETTINGS.*kept;
}

void ps_keep_setting(const uint8_t setting, const uint8_t value) {
  SETTINGS.*SETTINGS_KEPT[setting] = value;
  SETTINGS.saveToFile();
}

bool ps_has_place(const uint8_t place) {
  if (place == REMOTE) return bleturner::status().compiledIn;
  return place != CLOCK || halClock.isAvailable();
}

void ps_open_place(void* host, const uint8_t place) {
  static_cast<paperside::SettingsActivity&>(*static_cast<paperside::Surface*>(host)).openPlace(place);
}

}  // extern "C"

namespace paperside {

void SettingsActivity::onEnter() {
  Activity::onEnter();
  screen = ps_settings_new(host());
  open();
}

void SettingsActivity::onExit() {
  Activity::onExit();
  closeRouting();
  ps_settings_free(std::exchange(screen, nullptr));
}

void SettingsActivity::openPlace(const uint8_t place) {
  std::unique_ptr<Activity> next;
  if (place == FONTS) {
    next = makeUniqueNoThrow<TextSettingsActivity>(renderer, mappedInput, &sdFontSystem.registry(),
                                                   TextSettingsActivity::Tab::Family);
  } else if (place == WIFI) {
    next = makeUniqueNoThrow<WifiSelectionActivity>(renderer, mappedInput, false);
  } else if (place == REMOTE) {
    next = makeUniqueNoThrow<BleSettingsActivity>(renderer, mappedInput);
  } else if (place == CLOCK) {
    next = makeUniqueNoThrow<ClockSettingsActivity>(renderer, mappedInput);
  } else {
    next = makeUniqueNoThrow<OtaUpdateActivity>(renderer, mappedInput);
  }
  if (!next) return;
  closeRouting();
  startActivityForResult(std::move(next), [this, place](const ActivityResult&) {
    if (place == WIFI) leaveWifi();
    send(Press::Changed);
  });
}

void SettingsActivity::send(const Press press, const size_t value) {
  if (ps_settings_input(screen, host(), static_cast<uint8_t>(press), value)) requestUpdate();
}

void SettingsActivity::loop() {
  using Button = MappedInputManager::Button;
  const auto meant = gesture();
  if (meant == Meaning::Next) return send(Press::Turn, 1);
  if (meant == Meaning::Previous) return send(Press::Turn, 0);
  if (const auto value = tapped()) return send(Press::Tap, *value);
  if (mappedInput.wasReleased(Button::Back)) return send(Press::Back);
  if (mappedInput.wasReleased(Button::Confirm)) return send(Press::Confirm);
  buttons.onNext([this] { send(Press::Next); });
  buttons.onPrevious([this] { send(Press::Previous); });
}

void SettingsActivity::draw(const PsRect& area) { ps_settings_draw(screen, host(), &area); }

void SettingsActivity::render(RenderLock&&) {
  if (screen) show(HalDisplay::FAST_REFRESH);
}

}  // namespace paperside
