#pragma once

#include <FreeInkUI.h>

#include <utility>

class GfxRenderer;

// What stands in the status bar of every screen, also on those of CrossPoint: the mark of Paperside with its menu, the
// time, that Sync is on, and that a phone is there.
namespace paperside::signs {

uint8_t count();
// `band` and `status` are those of the header that has the battery. It leaves the time to this, as the mark comes first.
void draw(const GfxRenderer& renderer, const freeink::ui::Rect& band, const freeink::ui::HeaderStatusProps& status,
          const char* time);

// How far the place of the mark goes from the left. 0 without a status bar.
int reach();
// Whether the mark is there on the screen.
bool isMark(int x, int y);
// Its menu is open, so it is white on black, as the menu that is open on a Mac.
void press(bool isOpen);
// A screen without a status bar comes.
void clear();

}  // namespace paperside::signs
