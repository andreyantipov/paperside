#include <CrossPointSettings.h>
#include <HalClock.h>
#include <Rtc.h>

#include <ctime>

#include "RustText.h"
#include "util/Timezones.h"

namespace {

// How far the two offsets that a phone tells lie apart: half a year, so that one of them is in summer.
constexpr time_t HALF_A_YEAR = 182 * 86400;

// In minutes, by the rule that is set now.
int offsetAt(const time_t when) {
  tm utc{};
  tm local{};
  gmtime_r(&when, &utc);
  localtime_r(&when, &local);
  int days = local.tm_yday - utc.tm_yday;
  // At the turn of the year.
  if (days > 1) days = -1;
  if (days < -1) days = 1;
  return days * 24 * 60 + (local.tm_hour - utc.tm_hour) * 60 + local.tm_min - utc.tm_min;
}

// The zone that was chosen stays if it has the same time as the phone. Otherwise the first one that has it, now and in
// half a year, takes its place.
void setZone(const time_t now, const int offset, const int later) {
  const auto fits = [&] { return offsetAt(now) == offset && offsetAt(now + HALF_A_YEAR) == later; };
  if (fits()) return;
  for (size_t zone = 0; zone < timezones::count(); ++zone) {
    halClock.setTimezone(timezones::table()[zone].posixTz);
    if (!fits()) continue;
    SETTINGS.clockTimezone = static_cast<uint8_t>(zone);
    SETTINGS.clockDst = CrossPointSettings::CLOCK_DST_AUTO;
    SETTINGS.saveToFile();
    break;
  }
  timezones::applyToClock();
}

}  // namespace

// The other half of ../../src/device/clock.rs.
extern "C" {
bool ps_clock(const PsOut out, void* context) {
  // A clock that was never set is somewhere before this.
  constexpr int FIRST_YEAR = 2027 - 1900;
  tm local{};
  if (!halClock.localTime(local) || local.tm_year < FIRST_YEAR) return false;
  char text[16];
  strftime(text, sizeof(text), "%Y%m%d-%H%M%S", &local);
  return paperside::send(out, context, text);
}

void ps_set_clock(const int64_t seconds, const int32_t offset, const int32_t later) {
  // It goes wrong by less than this between two meetings, and setting it costs a moment.
  constexpr time_t ENOUGH = 20;
  const auto now = static_cast<time_t>(seconds);
  time_t shown = 0;
  if (!halClock.utcNow(shown) || shown > now + ENOUGH || shown < now - ENOUGH) {
    tm utc{};
    gmtime_r(&now, &utc);
    Rtc::DateTime time;
    time.year = static_cast<uint16_t>(utc.tm_year + 1900);
    time.month = static_cast<uint8_t>(utc.tm_mon + 1);
    time.day = static_cast<uint8_t>(utc.tm_mday);
    time.hour = static_cast<uint8_t>(utc.tm_hour);
    time.minute = static_cast<uint8_t>(utc.tm_min);
    time.second = static_cast<uint8_t>(utc.tm_sec);
    time.weekday = static_cast<uint8_t>(utc.tm_wday);
    Rtc chip;
    if (!chip.begin() || !chip.set(time)) return;
    // This makes it read the chip again.
    timezones::applyToClock();
  }
  setZone(now, offset, later);
}
}
