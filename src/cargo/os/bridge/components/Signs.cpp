#include "Signs.h"

#include <FreeInkUIGfxRenderer.h>
#include <FreeInkUIIcon.h>
#include <GfxRenderer.h>

#include "Icons.h"
#include "components/UIScale.h"
#include "fontIds.h"
#include "paperside/network/Link.h"

namespace fui = freeink::ui;

namespace paperside::signs {

uint8_t count() { return link.isShown() ? 1 + link.isConnected() : 0; }

void draw(const GfxRenderer& renderer, const fui::Rect& band, const fui::HeaderStatusProps& status) {
  const uint8_t signs = count();
  if (signs == 0) return;
  const auto spec = uiScaleSpec();
  // The header has its label in this font, whatever size the rest of the text has.
  fui::GfxRendererFrame<1> frame(renderer, SMALL_FONT_ID, spec.bodyFontId, spec.titleFontId);
  auto& target = frame.target;
  target.setFont(fui::GfxRendererTarget::FONT_LABEL, SMALL_FONT_ID);
  const auto& battery = status.battery;
  // The battery has two pixels more at its end.
  int right = band.right() - status.edgeInset - battery.glyphWidth - 2;
  if (battery.label) {
    right -= battery.gap + target.measureText(battery.text.font, battery.label, battery.text).width;
  }
  const auto icon = [&](const freeink::Icon& image) {
    constexpr int GAP = 12;
    right -= GAP + image.w;
    const fui::Rect area{static_cast<int16_t>(right), static_cast<int16_t>(band.y + (status.stripHeight - image.h) / 2),
                         static_cast<int16_t>(image.w), static_cast<int16_t>(image.h)};
    target.bitmap(area, fui::bitmapFromIcon(image), fui::BitmapMode::Center, fui::Paint::solid(fui::Color::Black));
  };
  icon(statusWifiIcon);
  if (signs > 1) icon(statusSyncIcon);
}

}  // namespace paperside::signs
