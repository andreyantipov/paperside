#include "Rest.h"

#include <Arduino.h>
#include <BatteryMonitor.h>
#include <FreeInkUIGfxRenderer.h>
#include <FreeInkUIIcon.h>
#include <GfxRenderer.h>
#include <HalGPIO.h>
#include <Logging.h>

#include <algorithm>
#include <atomic>

#include "fontIds.h"
#include "paperside/components/Icons.h"
#include "paperside/components/Logo.h"
#include "paperside/components/Surface.h"

// The other half of ../../src/device/system.rs.
extern "C" {
int16_t ps_asleep_height();
void ps_asleep_draw(void* host, const PsRect* band, uint8_t kind, uint8_t percent);
}

namespace {

std::atomic<paperside::rest::Wish> wished{paperside::rest::Wish::Nothing};

enum class Kind : uint8_t { Charging, Charged, Updating, Off };

unsigned shownUpdate = 0;

class Band final : public paperside::Surface {
 public:
  Band(GfxRenderer& renderer, const Kind kind, const unsigned percent)
      : Surface(renderer), kind(kind), percent(static_cast<uint8_t>(std::min(percent, 100U))) {}

  void show() {
    openSurface();
    renderUi();
  }

 private:
  void draw(const PsRect& area) override {
    const int16_t height = ps_asleep_height();
    const PsRect band{area.x, static_cast<int16_t>(area.y + area.height - height), area.width, height};
    ps_asleep_draw(host(), &band, static_cast<uint8_t>(kind), percent);
  }

  Kind kind;
  uint8_t percent;
};

}  // namespace

namespace paperside::rest {

void ask(const Wish wish) { wished = wish; }

Wish take() { return wished.exchange(Wish::Nothing); }

void drawSign(GfxRenderer& renderer, const Sign sign, const bool isDark) {
  constexpr int MARK = 120;
  constexpr int GAP = 24;
  struct Word {
    const freeink::Icon& sign;
    const char* text;
  };
  // Picco speaks for itself here. Everywhere else it is a tool that says what it does.
  static constexpr Word WORDS[] = {{bootIcon, "I'm waking up"},
                                   {sleepIcon, "I'm dreaming"},
                                   {updateIcon, "I'm learning new things"},
                                   {offIcon, "See you soon"}};
  const auto& [image, words] = WORDS[static_cast<uint8_t>(sign)];
  const int middle = renderer.getScreenWidth() / 2;
  const int top = (renderer.getScreenHeight() - MARK) / 2;
  renderer.clearScreen();
  renderer.drawImage(Logo120, middle - MARK / 2, top, MARK, MARK);
  // Both in one line, and together in the middle.
  constexpr int BETWEEN = 12;
  const int width = image.w + BETWEEN + renderer.getTextWidth(UI_12_FONT_ID, words);
  const int left = middle - width / 2;
  const int line = top + MARK + GAP;
  const int height = renderer.getLineHeight(UI_12_FONT_ID);
  renderer.drawText(UI_12_FONT_ID, left + image.w + BETWEEN, line, words);
  freeink::ui::GfxRendererTarget target(renderer);
  const freeink::ui::Rect area{static_cast<int16_t>(left), static_cast<int16_t>(line + (height - image.h) / 2),
                               static_cast<int16_t>(image.w), static_cast<int16_t>(image.h)};
  target.bitmap(area, freeink::ui::bitmapFromIcon(image), freeink::ui::BitmapMode::Center,
                freeink::ui::Paint::solid(freeink::ui::Color::Black));
  if (isDark) renderer.invertScreen();
}

int height() { return ps_asleep_height(); }

void drawCharge(GfxRenderer& renderer, const bool isCharging, const uint16_t percent) {
  Band(renderer, isCharging ? Kind::Charging : Kind::Charged, percent).show();
}

void beginUpdate(GfxRenderer& renderer) {
  shownUpdate = 0;
  drawSign(renderer, Sign::Update);
  Band(renderer, Kind::Updating, 0).show();
  renderer.displayBuffer(HalDisplay::HALF_REFRESH);
}

void showUpdate(GfxRenderer& renderer, const unsigned percent) {
  const unsigned done = std::min(percent, 100U) / 10 * 10;
  if (done == shownUpdate) return;
  shownUpdate = done;
  Band(renderer, Kind::Updating, done).show();
  renderer.displayBuffer(HalDisplay::FAST_REFRESH);
}

void showOff(GfxRenderer& renderer) {
  drawSign(renderer, Sign::Off);
  Band(renderer, Kind::Off, 0).show();
  renderer.displayBuffer(HalDisplay::HALF_REFRESH);
}

void cutPower() {
  // With a cable the power stays on anyway, and the battery would not charge.
  if (gpio.isUsbConnected()) return;
  if (!BatteryMonitor::enterShipMode()) {
    LOG_INF("REST", "The charger of this Picco cannot cut the battery off");
    return;
  }
  // The charger takes a moment.
  delay(1000);
}

}  // namespace paperside::rest
