#include "Surface.h"

#include <GfxRenderer.h>

#include <iterator>
#include <utility>

#include "HapticFeedback.h"
#include "components/UITheme.h"
#include "components/icons/settings2.h"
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
  bool centered;
  uint8_t lines;
};
}

namespace {

constexpr fui::ActionId TOUCH = 1;

fui::Rect rect(const PsRect& area) { return {area.x, area.y, area.width, area.height}; }

Surface& surfaceOf(void* host) { return *static_cast<Surface*>(host); }

fui::TextStyle textStyle(const fui::ThemeTokens& theme, const PsStyle& style) {
  fui::TextStyle result = style.font == 0 ? theme.smallText : style.font == 1 ? theme.bodyText : theme.titleText;
  result.bold = result.bold || style.bold;
  if (style.centered) result.align = fui::TextAlign::Center;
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

void ps_stroke(void* host, const PsRect* area, const uint8_t line, const uint8_t radius) {
  surfaceOf(host).shown->target().stroke(rect(*area), fui::Paint::solid(fui::Color::Black), line, radius);
}

void ps_fill(void* host, const PsRect* area, const uint8_t radius) {
  surfaceOf(host).shown->target().fill(rect(*area), fui::Paint::solid(fui::Color::Black), radius);
}

void ps_draw_sheet(void* host, const PsRect* area) {
  constexpr int16_t LINE = 2;
  auto& target = surfaceOf(host).shown->target();
  target.fill(rect(*area), fui::Paint::solid(fui::Color::White), 0);
  target.fill({area->x, area->y, area->width, LINE}, fui::Paint::solid(fui::Color::Black), 0);
}

void ps_draw_icon(void* host, const uint8_t icon, const int32_t x, const int32_t y) {
  static constexpr const uint8_t* ICONS[] = {Settings2Icon};
  constexpr int SIZE = 32;
  if (icon < std::size(ICONS)) surfaceOf(host).target().drawIcon(ICONS[icon], x, y, SIZE);
}

bool ps_draw_cover(void* host, const size_t slot, const uint8_t* path, const size_t length, const PsRect* area) {
  return surfaceOf(host).cover(slot, text(path, length), rect(*area));
}

void ps_draw_code(void* host, const PsRect* area, const uint8_t* value, const size_t length) {
  QrUtils::drawQrCode(surfaceOf(host).target(), Rect{area->x, area->y, area->width, area->height}, text(value, length));
}

void ps_touchable(void* host, const PsRect* area, const size_t value) {
  surfaceOf(host).shown->frame().hit(rect(*area), TOUCH, static_cast<int16_t>(value), fui::InputTouch,
                                     fui::StateNormal);
}

}  // extern "C"

namespace paperside {

void Surface::openSurface() {
  resetUi();
  app.on(
      TOUCH,
      [](const fui::ActionEvent& event, void* user) {
        auto& self = *static_cast<Surface*>(user);
        self.touched = event.value;
        self.app.clearTapFlash();
      },
      this);
  app.setScreen(
      [](UiScreen& screen, void* user) {
        auto& self = *static_cast<Surface*>(user);
        const auto& metrics = UITheme::getInstance().getMetrics();
        const int top = metrics.topPadding + metrics.batteryBarHeight;
        const PsRect area{0, static_cast<int16_t>(top), static_cast<int16_t>(self.gfx.getScreenWidth()),
                          static_cast<int16_t>(self.gfx.getScreenHeight() - top)};
        self.shown = &screen;
        self.draw(area);
        self.shown = nullptr;
      },
      this);
}

std::optional<size_t> Surface::tapped(const MappedInputManager& input) {
  touched.reset();
  if (!routeTouch(input).snap.touchReleased || !touched) return std::nullopt;
  haptic_feedback::touchAction();
  return std::exchange(touched, std::nullopt);
}

void Surface::paint() {
  gfx.clearScreen();
  renderUi();
  // The same band as on every other screen, so the clock and the battery never move.
  const auto& metrics = UITheme::getInstance().getMetrics();
  GUI.drawHeader(gfx, Rect{0, metrics.topPadding, gfx.getScreenWidth(), metrics.batteryBarHeight}, nullptr);
}

}  // namespace paperside
