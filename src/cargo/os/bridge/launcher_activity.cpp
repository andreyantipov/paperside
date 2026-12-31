#include "launcher_activity.h"

#include <BoardConfig.h>
#include <Epub.h>
#include <FsHelpers.h>
#include <GfxRenderer.h>
#include <HalDisplay.h>
#include <HalStorage.h>
#include <LibraryBuilder.h>
#include <LibraryIndexFile.h>
#include <Logging.h>
#include <Memory.h>
#include <Xtc.h>

#include <algorithm>
#include <string>
#include <utility>

#include "CrossPointSettings.h"
#include "HapticFeedback.h"
#include "MappedInputManager.h"
#include "RecentBooksStore.h"
#include "activities/ActivityManager.h"
#include "components/UITheme.h"
#include "components/icons/folder.h"
#include "components/icons/library.h"
#include "components/icons/settings2.h"
#include "components/icons/transfer.h"
#include "util/BookProgress.h"

namespace fui = freeink::ui;

// The other half of ../src/device/launcher.rs and ../src/canvas.rs. Text has a length and no terminator.
extern "C" {
using PsOut = bool (*)(void* context, const uint8_t* bytes, size_t length);
using PsEachBook = bool (*)(void* context, const uint8_t* path, size_t pathLength, const uint8_t* title,
                            size_t titleLength, const uint8_t* author, size_t authorLength);
struct PsRect {
  int16_t x, y, width, height;
};
struct PsStyle {
  uint8_t font;
  bool bold;
  bool centered;
  uint8_t lines;
};

void* ps_launcher_new(void* host);
void ps_launcher_free(void* launcher);
bool ps_launcher_input(const void* launcher, void* host, uint8_t kind, size_t value);
bool ps_launcher_idle(const void* launcher, void* host);
void ps_launcher_draw(const void* launcher, void* host, const PsRect* area);
}

namespace {

enum Input : uint8_t { TAP, NEXT, PREVIOUS, CONFIRM, BACK };

constexpr fui::ActionId TOUCH = 1;

std::string text(const uint8_t* bytes, const size_t length) {
  return std::string(reinterpret_cast<const char*>(bytes), length);
}

const uint8_t* bytes(const std::string& value) { return reinterpret_cast<const uint8_t*>(value.data()); }

fui::Rect rect(const PsRect& area) { return {area.x, area.y, area.width, area.height}; }

paperside::LauncherActivity& activity(void* host) { return *static_cast<paperside::LauncherActivity*>(host); }

fui::TextStyle textStyle(const fui::ThemeTokens& theme, const PsStyle& style) {
  fui::TextStyle result = style.font == 0 ? theme.smallText : style.font == 1 ? theme.bodyText : theme.titleText;
  result.bold = result.bold || style.bold;
  if (style.centered) result.align = fui::TextAlign::Center;
  result.maxLines = style.lines;
  return result;
}

bool send(const PsEachBook each, void* context, const std::string& path, const std::string& title,
          const std::string& author) {
  return each(context, bytes(path), path.size(), bytes(title), title.size(), bytes(author), author.size());
}

// Passes on the file of a cover at this height, made from the book if `make` is set.
bool findCover(const std::string& path, const int height, const bool make, const PsOut out, void* context) {
  const int pixels = UITheme::coverThumbPixels(height);
  const auto find = [&](auto book, const auto& create) {
    if (!book) return false;
    const std::string cover = book->getThumbBmpPath(pixels);
    if (!Storage.exists(cover.c_str()) && !(make && create(*book))) return false;
    // An empty file marks a book without a cover.
    HalFile image;
    if (!Storage.openFileForRead("HOME", cover, image) || image.size() == 0) return false;
    return out(context, bytes(cover), cover.size());
  };
  // The parsers are too large for the stack.
  if (FsHelpers::hasEpubExtension(path)) {
    return find(makeUniqueNoThrow<Epub>(path, "/.crosspoint"),
                [&](Epub& book) { return book.generateThumbBmpFromSource(pixels); });
  }
  if (FsHelpers::hasXtcExtension(path)) {
    return find(makeUniqueNoThrow<Xtc>(path, "/.crosspoint"),
                [&](Xtc& book) { return book.load() && book.generateThumbBmp(pixels); });
  }
  return false;
}

}  // namespace

extern "C" {

void ps_recent_books(const PsEachBook each, void* context) {
  for (const auto& book : RECENT_BOOKS.getBooks()) {
    if (!RecentBooksStore::isMissing(book) && !send(each, context, book.path, book.title, book.author)) return;
  }
}

void ps_library_books(const PsEachBook each, void* context) {
  struct Reader {
    library::LibraryIndexFile index;
    library::ClixRecord record;
  };
  auto reader = makeUniqueNoThrow<Reader>();
  if (!reader) return;
  auto& [index, record] = *reader;
  if (!index.open(library::libraryIndexPath())) {
    index.close();
    library::BuildStats stats;
    if (!library::buildLibraryIndex("/", stats, SETTINGS.libraryUseMetadata != 0) ||
        !index.open(library::libraryIndexPath())) {
      LOG_ERR("HOME", "The library cannot be read");
      return;
    }
  }
  std::string path;
  std::string title;
  std::string author;
  for (uint16_t row = 0; row < index.bookCount(); ++row) {
    if (!index.readRecord(index.ordinalForRow(library::SortOrder::RecentDesc, row), record) ||
        !index.readPath(record, path) || !Storage.exists(path.c_str()) ||
        (!index.readTitle(record, title) && !index.readName(record, title))) {
      continue;
    }
    author.clear();
    index.readAuthor(record, author);
    if (index.ioFailed() || !send(each, context, path, title, author)) return;
  }
}

int32_t ps_progress(const uint8_t* path, const size_t length) { return loadBookProgress(text(path, length)); }

bool ps_find_cover(const uint8_t* path, const size_t length, const int32_t height, const PsOut out, void* context) {
  return findCover(text(path, length), height, false, out, context);
}

bool ps_make_cover(void* host, const size_t slot, const uint8_t* path, const size_t length, const int32_t height,
                   const PsOut out, void* context) {
  if (!findCover(text(path, length), height, true, out, context)) return false;
  RenderLock lock;
  activity(host).covers.invalidate(slot);
  return true;
}

void ps_open_book(const uint8_t* path, const size_t length) { activityManager.goToReader(text(path, length)); }

void ps_open_place(const uint8_t place) {
  if (place == 0) activityManager.goToLibrary();
  if (place == 1) activityManager.goToFileBrowser();
  if (place == 2) activityManager.goToFileTransfer();
  if (place == 3) activityManager.goToSettings();
}

void ps_draw_text(void* host, const PsRect* area, const uint8_t* value, const size_t length, const PsStyle* style) {
  auto& screen = *activity(host).screen;
  screen.target().text(rect(*area), text(value, length).c_str(), textStyle(screen.theme(), *style));
}

int32_t ps_text_height(void* host, const uint8_t* value, const size_t length, const PsStyle* style,
                       const int32_t width) {
  auto& screen = *activity(host).screen;
  return fui::measureWrappedText(screen.target(), text(value, length).c_str(), textStyle(screen.theme(), *style),
                                 static_cast<int16_t>(width))
      .height;
}

void ps_stroke(void* host, const PsRect* area, const uint8_t line, const uint8_t radius) {
  activity(host).screen->target().stroke(rect(*area), fui::Paint::solid(fui::Color::Black), line, radius);
}

void ps_fill(void* host, const PsRect* area, const uint8_t radius) {
  activity(host).screen->target().fill(rect(*area), fui::Paint::solid(fui::Color::Black), radius);
}

void ps_draw_icon(void* host, const uint8_t icon, const int32_t x, const int32_t y) {
  static constexpr const uint8_t* ICONS[] = {LibraryIcon, FolderIcon, TransferIcon, Settings2Icon};
  constexpr int SIZE = 32;
  if (icon < std::size(ICONS)) activity(host).target().drawIcon(ICONS[icon], x, y, SIZE);
}

bool ps_draw_cover(void* host, const size_t slot, const uint8_t* path, const size_t length, const PsRect* area) {
  return activity(host).covers.paint(rect(*area), slot, text(path, length));
}

void ps_touchable(void* host, const PsRect* area, const size_t value) {
  activity(host).screen->frame().hit(rect(*area), TOUCH, static_cast<int16_t>(value), fui::InputTouch,
                                     fui::StateNormal);
}

}  // extern "C"

namespace paperside {

LauncherActivity::LauncherActivity(GfxRenderer& renderer, MappedInputManager& mappedInput, const bool cleanFirstRefresh)
    // The emulator and CrossPoint's logs know the first screen by this name.
    : Activity("Home", renderer, mappedInput), UiAppHost(renderer), covers(renderer), cleanRefresh(cleanFirstRefresh) {}

void LauncherActivity::onEnter() {
  Activity::onEnter();
  launcher = ps_launcher_new(this);
  covers.begin();
  resetUi();
  app.on(
      TOUCH,
      [](const fui::ActionEvent& event, void* user) {
        auto& self = *static_cast<LauncherActivity*>(user);
        self.touched = event.value;
        self.app.clearTapFlash();
      },
      this);
  app.setScreen(
      [](UiScreen& screen, void* user) {
        auto& self = *static_cast<LauncherActivity*>(user);
        const auto& metrics = UITheme::getInstance().getMetrics();
        const int side = std::max<int>(metrics.headerSidePadding, BoardConfig::ACTIVE.cornerRadius) + 6;
        const int top = metrics.topPadding + metrics.batteryBarHeight + 24;
        const PsRect area{static_cast<int16_t>(side), static_cast<int16_t>(top),
                          static_cast<int16_t>(self.renderer.getScreenWidth() - 2 * side),
                          static_cast<int16_t>(self.renderer.getScreenHeight() - side - top)};
        self.screen = &screen;
        ps_launcher_draw(self.launcher, &self, &area);
        self.screen = nullptr;
      },
      this);
  requestUpdate();
}

void LauncherActivity::onExit() {
  Activity::onExit();
  closeRouting();
  ps_launcher_free(std::exchange(launcher, nullptr));
}

void LauncherActivity::send(const uint8_t kind, const size_t value) {
  if (ps_launcher_input(launcher, this, kind, value)) requestUpdate();
}

void LauncherActivity::loop() {
  touched.reset();
  const auto touch = routeTouch(mappedInput);
  if (touch.snap.touchReleased && touched) {
    haptic_feedback::touchAction();
    return send(TAP, *touched);
  }
  if (mappedInput.wasReleased(MappedInputManager::Button::Confirm)) return send(CONFIRM);
  if (mappedInput.wasReleased(MappedInputManager::Button::Back)) return send(BACK);
  buttons.onNext([this] { send(NEXT); });
  buttons.onPrevious([this] { send(PREVIOUS); });
  if (routingReady() && ps_launcher_idle(launcher, this)) requestUpdate();
}

void LauncherActivity::render(RenderLock&&) {
  if (!launcher) return;
  renderer.clearScreen();
  covers.prepare();
  renderUi();
  // The same band as on every other screen, so the clock and the battery never move.
  const auto& metrics = UITheme::getInstance().getMetrics();
  GUI.drawHeader(renderer, Rect{0, metrics.topPadding, renderer.getScreenWidth(), metrics.batteryBarHeight}, nullptr);
  renderer.displayBuffer(cleanRefresh ? HalDisplay::HALF_REFRESH : HalDisplay::FAST_REFRESH);
  cleanRefresh = false;
}

}  // namespace paperside
