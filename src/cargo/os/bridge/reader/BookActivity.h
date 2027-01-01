#pragma once

#include <Epub.h>
#include <Epub/Page.h>
#include <Epub/Section.h>
#include <HalMemory.h>

#include <atomic>
#include <memory>
#include <optional>
#include <string>
#include <vector>

#include "activities/reader/ReaderActivity.h"
#include "paperside/components/Surface.h"

namespace paperside {

// A book that is open. What it shows is decided in the crate `books-app`; CrossPoint lays out the text and draws it.
class BookActivity final : public ReaderActivity, public Surface {
 public:
  BookActivity(GfxRenderer& renderer, MappedInputManager& mappedInput, std::string path, bool fastFirstRefresh)
      // The emulator and CrossPoint's logs know the reader by this name.
      : ReaderActivity("EpubReader", renderer, mappedInput, std::move(path), fastFirstRefresh), Surface(renderer) {}
  void onExit() override;
  ~BookActivity() override;

  void loop() override;
  bool skipLoopDelay() override;
  ScreenshotInfo getScreenshotInfo() const override;

  // For the functions that Rust calls, always while this thread has the RenderLock.
  std::shared_ptr<Epub> epub;
  std::unique_ptr<Section> section;
  bool openChapter(int chapter);
  bool begin();
  bool build(int pages);
  bool load(int at);
  bool change(uint8_t setting, bool more);

 private:
  // Somebody went back to the library. Every other way out leaves the book open.
  bool isClosed = false;
  struct Margins {
    int top, right, bottom, left;
  };
  struct Scene {
    uint8_t kind;
    uint8_t percent;
    uint32_t page;
    uint32_t total;
  };

  bool loadBook() override;
  bool handleLoadFailure() override;
  std::string getBookTitle() const override { return epub ? epub->getTitle() : ""; }
  std::string getBookAuthor() const override { return epub ? epub->getAuthor() : ""; }
  std::string getBookThumbBmpPath() const override { return epub ? epub->getThumbBmpPath() : ""; }
  bool pageTurn(bool forward) override;
  bool remoteShortcut(bool menu) override;
  bool inputOverPage() const override { return covered != 0 || endOfBookMenuActive(); }
  bool isAtEndOfBook() const override { return ended; }
  void onReturnFromEndOfBook() override;
  void onEndOfBookRendered() override;
  void renderBook() override;
  void draw(const PsRect& area) override;

  bool send(uint8_t kind, size_t value = 0);
  void learn();
  void feelTurn();
  void loopPanel();
  bool followLink();
  void turnQueued();
  void rest();
  bool isPressed() const;
  void warmNext();

  Margins margins() const;
  ReaderRenderSpec spec() const;
  void sayWaiting();
  void drawText();
  void drawStatus();
  void drawPage();
  void showPage();
  void showGrays(bool pictures, uint8_t* low, uint8_t* high);

  void* reader = nullptr;
  std::string failure;
  int chapter = 0;
  std::unique_ptr<Page> page;
  Scene scene{};

  // What the main loop knows without waiting for a page that is being drawn.
  std::atomic<bool> ended{false};
  std::atomic<bool> busy{false};
  std::atomic<uint8_t> covered{0};
  // What was decided last is on the screen.
  bool isShown = false;
  bool isWarm = true;
  int queued = 0;
  uint8_t orientation = 0;
  // Picco finds out by itself how it is held.
  bool turnsItself = false;
  uint32_t feltAt = 0;

  // Somebody waits for a page.
  bool isWaiting = false;
  bool hasSaidSo = false;
  uint32_t waitingSince = 0;
  bool radioStopped = false;

  int titleChapter = -1;
  std::string chapterTitle;
  HalMemory::PsramBuffer planes;
};

}  // namespace paperside
