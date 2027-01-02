#include "Signs.h"

#include <FreeInkUIGfxRenderer.h>
#include <FreeInkUIIcon.h>
#include <GfxRenderer.h>

#include <algorithm>
#include <atomic>
#include <mutex>
#include <utility>

#include "Icons.h"
#include "components/UIScale.h"
#include "fontIds.h"
#include "paperside/network/Link.h"

namespace fui = freeink::ui;

// Of ../../src/device/system.rs: where the menus begin, and so the black behind the mark and behind the name.
extern "C" {
int16_t ps_mark_left();
int16_t ps_name_left();
}

namespace {

// Lower than a finger is wide, so what is below it counts as well.
constexpr int BELOW = 62;
constexpr int FINGER = 66;
constexpr int GAP = 12;
constexpr int LINE = 2;
constexpr int NONE = -1;

std::atomic<bool> hasMark{false};
std::atomic<paperside::signs::Open> shownOpen{paperside::signs::Open::Nothing};
// Where the name ends. 0 if it has no menu.
std::atomic<int> nameEnd{0};
std::atomic<int> chosen{NONE};

// The screen is drawn by another task than the one that asks for the menu.
std::mutex mutex;
std::string shownName;
std::string shownMenu;

// Its line is as thick as those of the signs beside it.
void drawBattery(fui::GfxRendererTarget& target, const fui::BatteryIndicatorProps& battery, const int x, const int y) {
  constexpr int EDGE = 4;
  const auto rect = [&](const int left, const int top, const int width, const int height) {
    return fui::Rect{static_cast<int16_t>(x + left), static_cast<int16_t>(y + top), static_cast<int16_t>(width),
                     static_cast<int16_t>(height)};
  };
  const int width = battery.glyphWidth;
  const int height = battery.glyphHeight;
  const auto black = fui::Paint::solid(fui::Color::Black);
  target.stroke(rect(0, 0, width, height), black, LINE, EDGE);
  target.fill(rect(width + 1, height / 4, LINE, height - 2 * (height / 4)), black);
  const int inside = width - 2 * EDGE;
  const int filled = std::clamp((inside * battery.percent + 50) / 100, 1, inside);
  target.fill(rect(EDGE, EDGE, filled, height - 2 * EDGE),
              battery.charging ? fui::Paint::dither(fui::Color::DarkGray) : black);
}

}  // namespace

namespace paperside::signs {

const freeink::Icon& backSign() { return backIcon; }

uint8_t count() { return link.isShown() ? 1 + link.isConnected() : 0; }

void draw(const GfxRenderer& renderer, const fui::Rect& band, const fui::HeaderStatusProps& status,
          const char* time) {
  const auto spec = uiScaleSpec();
  fui::GfxRendererFrame<1> frame(renderer, spec.smallFontId, spec.bodyFontId, spec.titleFontId);
  auto& target = frame.target;
  const Open open = shownOpen;
  const int height = 2 * band.y + status.stripHeight;
  const auto fill = [&](const int x, const int y, const int width, const int high) {
    target.fill(fui::Rect{static_cast<int16_t>(x), static_cast<int16_t>(y), static_cast<int16_t>(width),
                          static_cast<int16_t>(high)},
                fui::Paint::solid(fui::Color::Black));
  };
  const auto middle = [&](const int high) { return band.y + (status.stripHeight - high) / 2; };
  const auto sign = [&](const freeink::Icon& image, const int x, const fui::Color color = fui::Color::Black) {
    const fui::Rect area{static_cast<int16_t>(x), static_cast<int16_t>(middle(image.h)),
                         static_cast<int16_t>(image.w), static_cast<int16_t>(image.h)};
    target.bitmap(area, fui::bitmapFromIcon(image), fui::BitmapMode::Center, fui::Paint::solid(color));
  };
  // By what is seen of them: a line of text has room for letters that are higher and lower than these.
  const auto words = [&](const char* text, fui::TextStyle style, const int x, const int width) {
    const auto ink = target.inkBounds(style.font, "H", style);
    target.text(fui::Rect{static_cast<int16_t>(x), static_cast<int16_t>(middle(ink.height) - ink.y),
                          static_cast<int16_t>(width), target.lineHeight(style.font)},
                text, style);
  };
  fill(0, height - LINE, renderer.getScreenWidth(), LINE);

  const int left = ps_mark_left() + GAP;
  int right = renderer.getScreenWidth() - left;
  if (time) {
    fui::TextStyle style = status.battery.text;
    style.bold = true;
    const int width = target.measureText(style.font, time, style).width;
    right -= width;
    words(time, style, right, width);
    right -= GAP;
  }
  right -= status.battery.glyphWidth + LINE + 1;
  drawBattery(target, status.battery, right, middle(status.battery.glyphHeight));
  const uint8_t signs = count();
  for (const auto* image : {signs > 0 ? &statusWifiIcon : nullptr, signs > 1 ? &statusSyncIcon : nullptr}) {
    if (!image) continue;
    right -= GAP + image->w;
    sign(*image, right);
  }

  const int nameLeft = ps_name_left();
  if (open == Open::Mark) fill(left - GAP, 0, statusMarkIcon.w + 2 * GAP, height);
  sign(statusMarkIcon, left, open == Open::Mark ? fui::Color::White : fui::Color::Black);
  hasMark = true;
  const std::lock_guard<std::mutex> lock(mutex);
  if (shownName.empty()) {
    nameEnd = 0;
    return;
  }
  fui::TextStyle style;
  style.font = fui::GfxRendererTarget::FONT_BODY;
  style.bold = true;
  const int width = std::min<int>(target.measureText(style.font, shownName.c_str(), style).width,
                                  right - nameLeft - 2 * GAP);
  if (open == Open::Name) {
    fill(nameLeft, 0, width + 2 * GAP, height);
    style.color = fui::Color::White;
  }
  words(shownName.c_str(), style, nameLeft + GAP, width);
  nameEnd = shownMenu.empty() ? 0 : nameLeft + std::max(width + 2 * GAP, FINGER);
}

void setName(std::string name) {
  const std::lock_guard<std::mutex> lock(mutex);
  shownName = std::move(name);
  shownMenu.clear();
}

void setMenu(std::string menu) {
  const std::lock_guard<std::mutex> lock(mutex);
  shownMenu = std::move(menu);
}

std::string menu() {
  const std::lock_guard<std::mutex> lock(mutex);
  return shownMenu;
}

int reach() { return hasMark ? ps_name_left() : 0; }

bool isMark(const int x, const int y) { return x < reach() && y < BELOW; }

bool isName(const int x, const int y) { return hasMark && x >= ps_name_left() && x < nameEnd && y < BELOW; }

void press(const Open open) { shownOpen = open; }

void choose(const size_t line) { chosen = static_cast<int>(line); }

std::optional<size_t> takeChosen() {
  const int line = chosen.exchange(NONE);
  return line == NONE ? std::nullopt : std::optional<size_t>(line);
}

void clear() {
  hasMark = false;
  nameEnd = 0;
}

}  // namespace paperside::signs
