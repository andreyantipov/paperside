#include "Signs.h"

#include <FreeInkUIGfxRenderer.h>
#include <FreeInkUIIcon.h>
#include <GfxRenderer.h>

#include <atomic>

#include "Icons.h"
#include "components/UIScale.h"
#include "fontIds.h"
#include "paperside/network/Link.h"

namespace fui = freeink::ui;

namespace {

// Smaller than a finger, so what is around it counts as well.
constexpr int REACH = 110;
constexpr int BELOW = 62;
std::atomic<bool> hasMark{false};
std::atomic<bool> isPressed{false};

}  // namespace

namespace paperside::signs {

uint8_t count() { return link.isShown() ? 1 + link.isConnected() : 0; }

void draw(const GfxRenderer& renderer, const fui::Rect& band, const fui::HeaderStatusProps& status,
          const char* time) {
  const auto spec = uiScaleSpec();
  fui::GfxRendererFrame<1> frame(renderer, spec.smallFontId, spec.bodyFontId, spec.titleFontId);
  auto& target = frame.target;
  const auto& battery = status.battery;
  constexpr int GAP = 12;
  const auto draw = [&](const freeink::Icon& image, const int x, const fui::Color color = fui::Color::Black) {
    const fui::Rect area{static_cast<int16_t>(x), static_cast<int16_t>(band.y + (status.stripHeight - image.h) / 2),
                         static_cast<int16_t>(image.w), static_cast<int16_t>(image.h)};
    target.bitmap(area, fui::bitmapFromIcon(image), fui::BitmapMode::Center, fui::Paint::solid(color));
  };
  // In line with what is below. The battery has two pixels more at its end.
  const int left = band.x + status.edgeInset + 2;
  if (isPressed) {
    const fui::Rect around{static_cast<int16_t>(left - GAP), 0, static_cast<int16_t>(statusMarkIcon.w + 2 * GAP),
                           static_cast<int16_t>(2 * band.y + status.stripHeight)};
    target.fill(around, fui::Paint::solid(fui::Color::Black));
  }
  draw(statusMarkIcon, left, isPressed ? fui::Color::White : fui::Color::Black);
  hasMark = true;
  if (time) {
    const auto ink = target.inkBounds(battery.text.font, time, battery.text);
    const auto width = target.measureText(battery.text.font, time, battery.text).width;
    const fui::Rect area{static_cast<int16_t>(left + statusMarkIcon.w + GAP),
                         static_cast<int16_t>(band.y + (status.stripHeight - ink.height) / 2 - ink.y), width,
                         target.lineHeight(battery.text.font)};
    target.text(area, time, battery.text);
  }

  const uint8_t signs = count();
  int right = band.right() - status.edgeInset - battery.glyphWidth - 2;
  if (battery.label) {
    right -= battery.gap + target.measureText(battery.text.font, battery.label, battery.text).width;
  }
  for (const auto* image : {signs > 0 ? &statusWifiIcon : nullptr, signs > 1 ? &statusSyncIcon : nullptr}) {
    if (!image) continue;
    right -= GAP + image->w;
    draw(*image, right);
  }
}

int reach() { return hasMark ? REACH : 0; }

bool isMark(const int x, const int y) { return x < reach() && y < BELOW; }

void press(const bool isOpen) { isPressed = isOpen; }

void clear() { hasMark = false; }

}  // namespace paperside::signs
