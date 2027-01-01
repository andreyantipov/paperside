#pragma once

#include <cstdint>

class GfxRenderer;

// How Picco comes to rest, and what its screen says meanwhile.
namespace paperside::rest {

enum class Wish : uint8_t { Nothing, Sleep, Off };

// Done by the main loop, which is the only one that can.
void ask(Wish wish);
Wish take();

// One screen for all of it: the mark, and below it what happens. It is not shown yet.
enum class Sign : uint8_t { Boot, Sleep, Update, Off };
void drawSign(GfxRenderer& renderer, Sign sign, bool isDark = true);

// The band at the bottom of the screen, over whatever is there.
int height();
void drawCharge(GfxRenderer& renderer, bool isCharging, uint16_t percent);

// These are shown at once. An update is drawn again whenever a tenth more of it is done.
void beginUpdate(GfxRenderer& renderer);
void showUpdate(GfxRenderer& renderer, unsigned percent);
void showOff(GfxRenderer& renderer);

// Cuts the battery off. Returns if that is not possible, as with a cable; then Picco sleeps as deeply as it can.
void cutPower();

}  // namespace paperside::rest
