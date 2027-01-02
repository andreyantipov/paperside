#include "SettingsActivity.h"

#include <BlePageTurner.h>
#include <HalClock.h>
#include <HalFrontlight.h>
#include <Memory.h>

#include <utility>

#include "CrossPointSettings.h"
#include "MappedInputManager.h"
#include "SdCardFontSystem.h"
#include "PlaceActivity.h"
#include "paperside/util/RustText.h"
#include "util/Timezones.h"

// The other half of ../../src/device/settings.rs.
extern "C" {
void* ps_settings_new(void* host);
void ps_settings_free(void* screen);
bool ps_settings_input(const void* screen, void* host, uint8_t kind, size_t value);
void ps_settings_draw(const void* screen, void* host, const PsRect* area);
}

using paperside::send;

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
    &CrossPointSettings::clockDst,
    &CrossPointSettings::clockFormat,
    &CrossPointSettings::clockShowInHeader,
};

// As `Long` there.
enum List : uint8_t { FONTS, ZONES };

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
  if (SETTINGS_KEPT[setting] == &CrossPointSettings::clockDst) timezones::applyToClock();
}

void ps_long_list(const uint8_t list, const PsOut out, void* context) {
  if (list == ZONES) {
    if (!halClock.isAvailable()) return;
    for (size_t zone = 0; zone < timezones::count(); ++zone) send(out, context, timezones::table()[zone].name);
    return;
  }
  // The one that is built in, and then those on the card.
  send(out, context, "Noto Sans");
  for (const auto& family : sdFontSystem.registry().getFamilies()) send(out, context, family.name);
}

size_t ps_chosen(const uint8_t list) {
  if (list == ZONES) return timezones::activeIndex();
  const auto& families = sdFontSystem.registry().getFamilies();
  for (size_t at = 0; at < families.size(); ++at) {
    if (families[at].name == SETTINGS.sdFontFamilyName) return at + 1;
  }
  return 0;
}

void ps_choose(const uint8_t list, const size_t at) {
  if (list == ZONES) {
    SETTINGS.clockTimezone = static_cast<uint8_t>(at);
    timezones::applyToClock();
  } else {
    // It is loaded when a book opens.
    const auto& families = sdFontSystem.registry().getFamilies();
    const char* name = at == 0 || at > families.size() ? "" : families[at - 1].name.c_str();
    SETTINGS.fontFamily = CrossPointSettings::NOTOSANS;
    snprintf(SETTINGS.sdFontFamilyName, sizeof(SETTINGS.sdFontFamilyName), "%s", name);
  }
  SETTINGS.saveToFile();
}

bool ps_has_place(const uint8_t place) {
  return static_cast<paperside::Own>(place) != paperside::Own::Remote || bleturner::status().compiledIn;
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
  auto next = makeUniqueNoThrow<PlaceActivity>(renderer, mappedInput, static_cast<Own>(place));
  if (!next) return;
  closeRouting();
  startActivityForResult(std::move(next), [this](const ActivityResult&) { send(Press::Changed); });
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
