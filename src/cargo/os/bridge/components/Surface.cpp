#include "Surface.h"

#include <FreeInkUIIcon.h>
#include <GfxRenderer.h>
#include <HalGPIO.h>
#include <HalPowerManager.h>
#include <Logging.h>

#include <atomic>
#include <iterator>
#include <utility>

#include "HapticFeedback.h"
#include "Icons.h"
#include "components/UIScale.h"
#include "components/UITheme.h"
#include "fontIds.h"
#include "paperside/util/RustText.h"
#include "util/QrUtils.h"

namespace fui = freeink::ui;
using paperside::Surface;
using paperside::text;

// The other half of ../../src/device/canvas.rs.
extern "C" {
struct PsStyle {
  uint8_t font;
  bool bold;
  uint8_t align;
  uint8_t lines;
  bool white;
};
}

namespace {

constexpr fui::ActionId TOUCH = 1;

constexpr int NOT_SHOWN = -1;
std::atomic<int> shownBattery{NOT_SHOWN};

fui::Rect rect(const PsRect& area) { return {area.x, area.y, area.width, area.height}; }

Surface& surfaceOf(void* host) { return *static_cast<Surface*>(host); }

// The last one of `Font` in ../../../ui/src/canvas.rs. Nothing else of a screen in Rust has the font for labels.
constexpr uint8_t LARGE = 3;

fui::TextStyle textStyle(const fui::ThemeTokens& theme, const PsStyle& style) {
  fui::TextStyle result = style.font == 0 ? theme.smallText : style.font == 1 ? theme.bodyText : theme.titleText;
  if (style.font == LARGE) result.font = fui::GfxRendererTarget::FONT_LABEL;
  result.color = style.white ? fui::Color::White : fui::Color::Black;
  result.bold = result.bold || style.bold;
  result.align = static_cast<fui::TextAlign>(style.align);
  result.maxLines = style.lines;
  return result;
}

}  // namespace

extern "C" {

void ps_draw_text(void* host, const PsRect* area, const uint8_t* value, const size_t length, const PsStyle* style) {
  auto& screen = *surfaceOf(host).shown;
  screen.target().text(rect(*area), text(value, length).c_str(), textStyle(screen.theme(), *style));
}

int32_t ps_text_height(void* host, const uint8_t* value, const size_t length, const PsStyle* style,
                       const int32_t width) {
  auto& screen = *surfaceOf(host).shown;
  return fui::measureWrappedText(screen.target(), text(value, length).c_str(), textStyle(screen.theme(), *style),
                                 static_cast<int16_t>(width))
      .height;
}

int32_t ps_text_width(void* host, const uint8_t* value, const size_t length, const PsStyle* style) {
  auto& screen = *surfaceOf(host).shown;
  const auto look = textStyle(screen.theme(), *style);
  return screen.target().measureText(look.font, text(value, length).c_str(), look).width;
}

void ps_pattern(void* host, const PsRect* area) {
  // Two pixels of eight in each direction, and the same between them: gray that does not hide the edge of a plate.
  constexpr int DOT = 2;
  constexpr int STEP = 8;
  const auto& gfx = surfaceOf(host).target();
  for (int y = area->y; y < area->y + area->height; ++y) {
    for (int x = area->x; x < area->x + area->width; ++x) {
      const int shift = y % STEP / (STEP / 2) * (STEP / 2);
      if (y % (STEP / 2) < DOT && (x + shift) % STEP < DOT) gfx.drawPixel(x, y);
    }
  }
}

void ps_stroke(void* host, const PsRect* area, const uint8_t line, const uint8_t radius) {
  surfaceOf(host).shown->target().stroke(rect(*area), fui::Paint::solid(fui::Color::Black), line, radius);
}

void ps_fill(void* host, const PsRect* area, const uint8_t radius) {
  surfaceOf(host).shown->target().fill(rect(*area), fui::Paint::solid(fui::Color::Black), radius);
}

void ps_clear(void* host, const PsRect* area, const uint8_t radius) {
  surfaceOf(host).shown->target().fill(rect(*area), fui::Paint::solid(fui::Color::White), radius);
}

void ps_draw_icon(void* host, const uint8_t icon, const int32_t x, const int32_t y, const bool white) {
  static constexpr const freeink::Icon* ICONS[] = {&settingsIcon, &nightIcon, &syncIcon, &bluetoothIcon, &booksIcon, &listIcon, &coversIcon, &homeIcon, &lightIcon, &backIcon, &plusIcon, &moreIcon, &refreshIcon, &autoIcon, &portraitIcon, &landscapeIcon, &forwardIcon, &keysIcon, &wifiIcon, &clockIcon, &downloadIcon, &aboutIcon};
  if (icon >= std::size(ICONS)) return;
  const auto& image = *ICONS[icon];
  const fui::Rect area{static_cast<int16_t>(x), static_cast<int16_t>(y), static_cast<int16_t>(image.w),
                       static_cast<int16_t>(image.h)};
  surfaceOf(host).shown->target().bitmap(area, fui::bitmapFromIcon(image), fui::BitmapMode::Center,
                                         fui::Paint::solid(white ? fui::Color::White : fui::Color::Black));
}

void ps_draw_picture(void* host, const uint32_t* rows, const int32_t x, const int32_t y, const bool white) {
  constexpr int SIZE = 32;
  auto& target = surfaceOf(host).target();
  for (int row = 0; row < SIZE; ++row) {
    for (int column = 0; column < SIZE; ++column) {
      if (rows[row] >> (SIZE - 1 - column) & 1) target.drawPixel(x + column, y + row, !white);
    }
  }
}

bool ps_draw_cover(void* host, const size_t slot, const uint8_t* path, const size_t length, const PsRect* area) {
  return surfaceOf(host).cover(slot, text(path, length), rect(*area));
}

void ps_draw_code(void* host, const PsRect* area, const uint8_t* value, const size_t length) {
  const std::string shown = text(value, length);
  // For who runs it in an emulator, where no camera is. A release does not write it.
  LOG_DBG("CODE", "%s", shown.c_str());
  QrUtils::drawQrCode(surfaceOf(host).target(), Rect{area->x, area->y, area->width, area->height}, shown);
}

void ps_touchable(void* host, const PsRect* area, const size_t value) {
  surfaceOf(host).shown->frame().hit(rect(*area), TOUCH, static_cast<int16_t>(value), fui::InputTouch,
                                     fui::StateNormal);
}

void ps_holdable(void* host, const PsRect* area, const size_t value) {
  auto& surface = surfaceOf(host);
  surface.canHold = true;
  surface.shown->frame().hit(rect(*area), TOUCH, static_cast<int16_t>(value), fui::InputTouch | fui::InputLongPress,
                             fui::StateNormal);
}

void ps_name(const uint8_t* name, const size_t length) { paperside::signs::setName(text(name, length)); }

void ps_menu(const uint8_t* menu, const size_t length) { paperside::signs::setMenu(text(menu, length)); }

void ps_slidable(void* host, const PsRect* area, const size_t value) {
  surfaceOf(host).shown->frame().hit(rect(*area), TOUCH, static_cast<int16_t>(value),
                                     fui::InputTouch | fui::InputDrag, fui::StateNormal);
}

}  // extern "C"

namespace paperside {

void Surface::openSurface() {
  resetUi();
  uiTarget.setFont(fui::GfxRendererTarget::FONT_LABEL, NOTOSANS_18_FONT_ID);
  app.on(
      TOUCH,
      [](const fui::ActionEvent& event, void* user) {
        auto& self = *static_cast<Surface*>(user);
        self.touched = event.value;
        self.isHeld = event.longPress;
        self.app.clearTapFlash();
      },
      this);
  app.setScreen(
      [](UiScreen& screen, void* user) {
        auto& self = *static_cast<Surface*>(user);
        const PsRect area{0, BAR, static_cast<int16_t>(self.gfx.getScreenWidth()),
                          static_cast<int16_t>(self.gfx.getScreenHeight() - BAR)};
        self.shown = &screen;
        self.canHold = false;
        self.draw(area);
        self.shown = nullptr;
      },
      this);
}

std::optional<size_t> Surface::tapped(const MappedInputManager& input) {
  touched.reset();
  if (!routeTouch(input, canHold).snap.touchReleased || !touched) return std::nullopt;
  haptic_feedback::touchAction();
  return std::exchange(touched, std::nullopt);
}

void Surface::paint(const bool over) {
  if (over) {
    gfx.fillRect(0, 0, gfx.getScreenWidth(), BAR, false);
  } else {
    gfx.clearScreen();
  }
  renderUi();
  drawBar();
}

void Surface::drawBar() {
  const auto& metrics = UITheme::getInstance().getMetrics();
  const Rect header{0, metrics.topPadding, gfx.getScreenWidth(), metrics.batteryBarHeight};
  GUI.drawHeader(gfx, header, nullptr);
  shownBattery = powerManager.getBatteryPercentage();
  shownSigns = signs::count();
  shownPower = gpio.isUsbConnected();
  shownAt = millis();
}

bool Surface::isStatusOld() const {
  // While it charges, it is worth to see that it does.
  constexpr uint32_t PAUSE = 60000;
  const bool hasPower = gpio.isUsbConnected();
  if (shownSigns != signs::count() || shownPower != hasPower) return true;
  return hasPower && millis() - shownAt > PAUSE && powerManager.getBatteryPercentage() != shownBattery;
}

uint8_t Surface::battery() {
  const int shown = shownBattery;
  return static_cast<uint8_t>(shown == NOT_SHOWN ? powerManager.getBatteryPercentage() : shown);
}

Surface::~Surface() { shownBattery = NOT_SHOWN; }

}  // namespace paperside
