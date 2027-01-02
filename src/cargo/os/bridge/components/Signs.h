#pragma once

#include <FreeInkUI.h>
#include <Icon.h>

#include <optional>
#include <string>

class GfxRenderer;

// What stands in the status bar, which is the same on every screen, also on those of CrossPoint: the mark of Paperside
// with its menu, the name of the app with the menu of that, and at the other end how things are.
namespace paperside::signs {

// Which menu is open. What it hangs from is white on black, as on a Mac.
enum class Open : uint8_t { Nothing, Mark, Name };

uint8_t count();
// Of the step back, the same on the screens of CrossPoint.
const freeink::Icon& backSign();
// `band` and `status` are those of the header, which leaves all of the bar to this.
void draw(const GfxRenderer& renderer, const freeink::ui::Rect& band, const freeink::ui::HeaderStatusProps& status,
          const char* time);

// Of the app on the screen. It has no menu until it says so.
void setName(std::string name);
// As `wire.rs` in the crate `paperside-ui` writes it.
void setMenu(std::string menu);
std::string menu();

// How far the place of the mark goes from the left. 0 without a status bar.
int reach();
// Whether the mark is there on the screen, or a name with a menu.
bool isMark(int x, int y);
bool isName(int x, int y);
void press(Open open);

// A line of the menu of the app was touched. The app takes it once it is in front again.
void choose(size_t line);
std::optional<size_t> takeChosen();

// Another screen comes, maybe without a status bar.
void clear();

}  // namespace paperside::signs
