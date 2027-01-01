#pragma once

#include <FreeInkUI.h>

class GfxRenderer;

// What stands beside the battery on every screen, also on those of CrossPoint: that Sync is on, and that a phone is there.
namespace paperside::signs {

uint8_t count();
// `band` and `status` are those of the header that has the battery.
void draw(const GfxRenderer& renderer, const freeink::ui::Rect& band, const freeink::ui::HeaderStatusProps& status);

}  // namespace paperside::signs
