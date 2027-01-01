#include "BookActivity.h"

#include <BlePageTurner.h>
#include <Epub/blocks/ImageBlock.h>
#include <FontCacheManager.h>
#include <GfxRenderer.h>
#include <HalDisplay.h>
#include <HalGPIO.h>
#include <HalStorage.h>
#include <HalTiltSensor.h>
#include <I18n.h>
#include <Logging.h>
#include <Memory.h>

#include <algorithm>
#include <cmath>
#include <iterator>
#include <utility>

#include "BookFontSystem.h"
#include "CrossPointSettings.h"
#include "HapticFeedback.h"
#include "MappedInputManager.h"
#include "ReaderFontSizes.h"
#include "ReaderLineSpacing.h"
#include "SdCardFontSystem.h"
#include "activities/ActivityManager.h"
#include "activities/reader/EpubReaderUtils.h"
#include "activities/reader/ReaderUtils.h"
#include "components/UITheme.h"
#include "paperside/util/Gesture.h"
#include "paperside/util/RustText.h"

using paperside::BookActivity;
using paperside::Surface;
using paperside::text;

// The other half of ../../src/device/reader.rs.
extern "C" {
struct PsLayout {
  uint8_t state;
  uint32_t pages;
  uint32_t total;
};
struct PsState {
  uint8_t cover;
  bool ended;
  bool busy;
};
// Of ../../src/device/apps.rs.
void ps_keep_open(const uint8_t* path, size_t length);
// Of ../../src/device/turn.rs.
bool ps_turn_begin();
void ps_turn_feel(float x, float y, float z);
void* ps_reader_new(void* host);
void ps_reader_free(void* reader);
void ps_reader_state(const void* reader, void* host, PsState* state);
bool ps_reader_input(void* reader, void* host, uint8_t kind, size_t value);
bool ps_reader_follow(void* reader, void* host, const uint8_t* link, size_t length);
void ps_reader_prepare(void* reader, void* host, void* scene);
void ps_reader_keep(void* reader, void* host);
void ps_reader_draw(void* reader, void* host, const PsRect* area);
}

namespace {

enum Input : uint8_t { TURN, SKIP, RETURN_FROM_END, IDLE, OPEN_PANEL, CLOSE_PANEL, TURN_PANEL, PRESS, LAY_OUT_AGAIN };
enum Cover : uint8_t { NOTHING, PART, EVERYTHING };
enum Kind : uint8_t { PAGE, END, FAILED };
enum Setting : uint8_t { SIZE, SPACING, MARGINS };

constexpr int64_t NONE = -1;
// A chapter that is larger, or takes longer, gets a word about why nothing happens.
constexpr size_t LARGE_CHAPTER = 96 * 1024;
constexpr uint32_t PATIENCE = 1000;
// What a few more pages need.
constexpr size_t MIN_FREE = 32 * 1024;
constexpr size_t MIN_BLOCK = 16 * 1024;
constexpr int MAX_QUEUED = 5;
// How often the sensor is asked how Picco is held.
constexpr uint32_t TURN_PAUSE = 400;

BookActivity& bookOf(void* host) { return static_cast<BookActivity&>(*static_cast<Surface*>(host)); }

template <typename T>
int64_t number(const std::optional<T>& value) {
  return value ? static_cast<int64_t>(*value) : NONE;
}

// Right now, which the input manager learns only in the next pass.
bool isTouchingButton() { return gpio.rawInputActive(); }

bool hasMemory() {
  const auto heap = HalMemory::getDefaultHeap();
  return heap.freeBytes >= MIN_FREE && heap.largestBlockBytes >= MIN_BLOCK;
}

std::vector<uint8_t> sizes() { return readerFontPointSizes(&sdFontSystem.registry(), SETTINGS.sdFontFamilyName); }

}  // namespace

extern "C" {

bool ps_book_title(void* host, const PsOut out, void* context) {
  return paperside::send(out, context, bookOf(host).epub->getTitle());
}

size_t ps_book_chapters(void* host) { return bookOf(host).epub->getSpineItemsCount(); }

size_t ps_book_first_chapter(void* host) { return std::max(0, bookOf(host).epub->getSpineIndexForTextReference()); }

bool ps_book_saved(void* host, const PsOut out, void* context) {
  const std::string path = bookOf(host).epub->getCachePath() + "/progress.bin";
  if (!Storage.exists(path.c_str())) return false;
  uint8_t bytes[16];
  HalFile file;
  const int count = Storage.openFileForRead("BOOK", path, file) ? file.read(bytes, sizeof(bytes)) : 0;
  out(context, bytes, std::max(0, count));
  return true;
}

bool ps_book_save(void* host, const size_t chapter, const size_t page, const size_t pages, const int64_t before) {
  const auto offset = before == NONE ? std::nullopt : std::optional<uint32_t>(before);
  return EpubReaderUtils::saveProgress(*bookOf(host).epub, chapter, page, pages, offset);
}

float ps_book_progress(void* host, const size_t chapter, const float read) {
  const auto& epub = *bookOf(host).epub;
  return epub.getBookSize() == 0 ? 0 : std::clamp(epub.calculateProgress(chapter, read), 0.0f, 1.0f);
}

bool ps_book_open(void* host, const size_t chapter) { return bookOf(host).openChapter(chapter); }

// What is laid out so far is written to the card here.
void ps_book_close(void* host) { bookOf(host).section.reset(); }

void ps_book_discard(void* host) {
  auto& section = bookOf(host).section;
  if (!section) return;
  section->abandonBuild();
  section->clearCache();
  section.reset();
}

void ps_book_layout(void* host, PsLayout* layout) {
  const auto& section = bookOf(host).section;
  *layout = {2, 0, 0};
  if (!section) return;
  const bool waits = section->isPartial() || (section->pageCount == 0 && !section->isBuildComplete());
  *layout = {static_cast<uint8_t>(section->isBuilding() ? 1 : waits ? 0 : 2), section->pageCount,
             section->estimatedTotalPages()};
}

bool ps_book_begin(void* host) { return bookOf(host).begin(); }

bool ps_book_build(void* host, const size_t pages) { return bookOf(host).build(pages); }

int64_t ps_book_text_before(void* host, const size_t page) {
  const auto& section = bookOf(host).section;
  return section ? number(section->getVisibleTextOffsetForPage(page)) : NONE;
}

int64_t ps_book_page_with(void* host, const uint32_t offset) {
  const auto& section = bookOf(host).section;
  return section ? number(section->getPageForVisibleTextOffset(offset)) : NONE;
}

int64_t ps_book_page_of(void* host, const uint8_t* anchor, const size_t length) {
  const auto& section = bookOf(host).section;
  if (!section) return NONE;
  const std::string name = text(anchor, length);
  auto page = section->findAnchor(name);
  // Looks through the whole chapter, so only once it is there.
  if (!page && !section->isBuilding() && !section->isPartial()) page = section->findUnindexedAnchor(name);
  return number(page);
}

bool ps_book_load(void* host, const size_t page) { return bookOf(host).load(page); }

int64_t ps_book_resolve(void* host, const uint8_t* link, const size_t length) {
  return bookOf(host).epub->resolveHrefToSpineIndex(text(link, length));
}

size_t ps_book_count_entries(void* host) { return std::max(0, bookOf(host).epub->getTocItemsCount()); }

int64_t ps_book_entry(void* host, const size_t at, uint8_t* level, const PsOut anchor, void* anchorContext,
                      const PsOut title, void* titleContext) {
  const auto entry = bookOf(host).epub->getTocItem(at);
  *level = std::max(0, entry.level - 1);
  paperside::send(anchor, anchorContext, entry.anchor);
  paperside::send(title, titleContext, entry.title);
  return entry.spineIndex;
}

int64_t ps_book_entry_of(void* host, const size_t chapter, const size_t page) {
  const auto& book = bookOf(host);
  return book.section ? book.section->getTocIndexForPage(page) : book.epub->getTocIndexForSpineIndex(chapter);
}

uint16_t ps_book_setting(void* host, const uint8_t setting) {
  if (setting == SIZE) return snapToNearestPointSize(sizes(), SETTINGS.fontPointSize);
  if (setting == MARGINS) return SETTINGS.screenMargin;
  const size_t at = std::min<size_t>(SETTINGS.lineSpacing, std::size(LINE_SPACING_MULTIPLIERS) - 1);
  return lroundf(LINE_SPACING_MULTIPLIERS[at] * 100);
}

bool ps_book_change(void* host, const uint8_t setting, const bool more) { return bookOf(host).change(setting, more); }

}  // extern "C"

namespace paperside {

// The activity manager has the RenderLock here.
BookActivity::~BookActivity() {
  ImageBlock::setExtractor(nullptr, nullptr);
  halTiltSensor.watchGravity(false);
  if (radioStopped) bleturner::afterPaint();
  if (reader) ps_reader_free(reader);
  section.reset();
  bookFontSystem.close();
}

void BookActivity::onExit() {
  ReaderActivity::onExit();
  const bool isOpen = reader && !isClosed && !ended;
  ps_keep_open(reinterpret_cast<const uint8_t*>(bookPath.data()), isOpen ? bookPath.size() : 0);
}

bool BookActivity::loadBook() {
  auto book = makeUniqueNoThrow<Epub>(bookPath, "/.crosspoint");
  if (!book) return false;
  const bool isNew = !Storage.exists((book->getCachePath() + "/book.bin").c_str());
  {
    std::optional<GfxRenderer::FrameBufferLoan> loan;
    if (isNew) {
      disableFastInitialRefresh();
      GUI.drawPopup(renderer, tr(STR_INDEXING));
      loan.emplace(renderer);
    }
    if (!book->load(true, SETTINGS.embeddedStyle == 0)) {
      LOG_ERR("BOOK", "Cannot open %s %s", bookPath.c_str(), book->getProtectionError().c_str());
      failure = book->getProtectionError().empty() ? "This book cannot be opened" : tr(STR_DRM_PROTECTED_FILE);
      return false;
    }
  }
  epub = std::move(book);
  epub->setupCacheDir();
  bookFontSystem.open(epub, renderer);
  ImageBlock::clearRenderFailures();
  ImageBlock::setExtractor(epub.get(), [](void* book, const char* from, const char* to) {
    return static_cast<Epub*>(book)->extractItemToFile(from, to);
  });
  orientation = SETTINGS.orientation;
  RenderLock lock;
  openSurface();
  reader = ps_reader_new(host());
  learn();
  return true;
}

bool BookActivity::handleLoadFailure() {
  requestUpdate();
  return true;
}

// The next functions are called by Rust.

bool BookActivity::openChapter(const int next) {
  section = makeUniqueNoThrow<Section>(epub, next, renderer);
  if (!section) return false;
  chapter = next;
  section->loadSectionFile(spec());
  return true;
}

bool BookActivity::begin() {
  if (!section) return false;
  const size_t before = chapter > 0 ? epub->getCumulativeSpineItemSize(chapter - 1) : 0;
  if (epub->getCumulativeSpineItemSize(chapter) - before > LARGE_CHAPTER && !section->hasHtmlCache()) sayWaiting();
  radioStopped |= bleturner::beforeChapterBuild() != bleturner::BuildRelease::NotHeld;
  std::optional<GfxRenderer::FrameBufferLoan> loan;
  if (isWaiting) loan.emplace(renderer);
  return section->startBuild(spec(), [this] { sayWaiting(); });
}

bool BookActivity::build(const int pages) {
  if (!section) return false;
  if (!isWaiting) return section->buildSomeMore(pages, &isTouchingButton);
  if (millis() - waitingSince > PATIENCE) sayWaiting();
  return section->buildSomeMore(pages);
}

bool BookActivity::load(const int at) {
  page = section ? section->loadPage(at) : nullptr;
  return page != nullptr;
}

bool BookActivity::change(const uint8_t setting, const bool more) {
  const auto step = [more](uint8_t& value, const int by, const int least, const int most) {
    const int next = std::clamp(value + (more ? by : -by), least, most);
    return std::exchange(value, static_cast<uint8_t>(next)) != next;
  };
  bool changed = false;
  if (setting == SIZE) {
    const auto all = sizes();
    const auto now = std::find(all.begin(), all.end(), snapToNearestPointSize(all, SETTINGS.fontPointSize));
    uint8_t at = now - all.begin();
    changed = step(at, 1, 0, all.size() - 1);
    SETTINGS.fontPointSize = all[at];
  } else if (setting == SPACING) {
    changed = step(SETTINGS.lineSpacing, 1, 0, std::size(LINE_SPACING_MULTIPLIERS) - 1);
  } else if (setting == MARGINS) {
    using S = CrossPointSettings;
    changed = step(SETTINGS.screenMargin, S::SCREEN_MARGIN_STEP, S::SCREEN_MARGIN_MIN, S::SCREEN_MARGIN_MAX);
  }
  if (!changed) return false;
  SETTINGS.saveToFile();
  sdFontSystem.ensureLoaded(renderer);
  return true;
}

void BookActivity::draw(const PsRect& area) { ps_reader_draw(reader, host(), &area); }

// From here on it is the other way round.

void BookActivity::learn() {
  PsState state{};
  ps_reader_state(reader, host(), &state);
  ended = state.ended;
  busy = state.busy;
  covered = state.cover;
}

// Needs the RenderLock.
bool BookActivity::send(const uint8_t kind, const size_t value) {
  const bool changed = ps_reader_input(reader, host(), kind, value);
  learn();
  if (changed) {
    isShown = false;
    requestUpdate();
  }
  return changed;
}

void BookActivity::feelTurn() {
  const uint32_t now = millis();
  // The controls were over the book, or it was just opened.
  if (now - feltAt > 4 * TURN_PAUSE) halTiltSensor.watchGravity(turnsItself = ps_turn_begin());
  if (now - feltAt < TURN_PAUSE) return;
  feltAt = now;
  float x = 0;
  float y = 0;
  float z = 0;
  if (turnsItself && halTiltSensor.readGravity(x, y, z)) ps_turn_feel(x, y, z);
}

void BookActivity::loop() {
  using Button = MappedInputManager::Button;
  if (!reader) {
    int x = 0;
    int y = 0;
    if (mappedInput.wasScreenTapped(x, y) || mappedInput.wasReleased(Button::Confirm) ||
        mappedInput.wasReleased(Button::Back) || mappedInput.wasReleased(Button::Up) ||
        mappedInput.wasReleased(Button::Down)) {
      finish();
    }
    return;
  }
  if (ended) return ReaderActivity::loop();
  rememberBookOnceRendered();
  clearEndOfBookOptionsIfNeeded();
  handleEndOfBookReached();
  feelTurn();
  // The screen was turned: by hand, in the app, or in the controls.
  if (orientation != SETTINGS.orientation) {
    RenderLock lock;
    orientation = SETTINGS.orientation;
    ReaderUtils::applyOrientation(renderer, orientation);
    send(LAY_OUT_AGAIN);
    return;
  }
  if (covered != NOTHING) return loopPanel();
  if (followLink()) return;

  const bool rtl = ReaderUtils::isRtlBookLanguage(epub->getLanguage());
  const bool gesture = ReaderUtils::isTouchMenuTap(renderer, mappedInput, rtl);
  if (gesture || mappedInput.wasReleased(Button::Confirm) ||
      mappedInput.homeButtonAction() == HomeButtonAction::ReaderMenu) {
    if (gesture) haptic_feedback::touchAction();
    remoteShortcut(true);
    return;
  }
  if (meaningOf(mappedInput, renderer, Place::App) == Meaning::Back) {
    isClosed = true;
    activityManager.goToLibrary();
    return;
  }
  if (handleBackNavigation() || handleTapZone(rtl)) return;

  const auto touch = ReaderUtils::detectTouchPageTurn(renderer, mappedInput, rtl);
  const auto button = ReaderUtils::detectPageTurn(mappedInput);
  const bool forward = touch.next || button.next;
  if (forward || touch.prev || button.prev) {
    const bool isTouch = touch.next || touch.prev;
    const auto held = isTouch ? touch.heldMs : mappedInput.getHeldTime();
    const bool skips = !button.fromTilt && SETTINGS.longPressButtonBehavior == SETTINGS.CHAPTER_SKIP &&
                       held >= ReaderUtils::SKIP_HOLD_MS;
    if (isTouch) haptic_feedback::touchAction(skips);
    if (skips) {
      RenderLock lock;
      queued = 0;
      send(SKIP, forward);
      return;
    }
    pageTurn(forward);
  }
  turnQueued();
  rest();
}

void BookActivity::loopPanel() {
  using Button = MappedInputManager::Button;
  const auto meant = meaningOf(mappedInput, renderer, covered == PART ? Place::Sheet : Place::App);
  const auto button = ReaderUtils::detectPageTurn(mappedInput);
  if (const auto value = tapped(mappedInput)) {
    RenderLock lock;
    // What can be touched next is known once it is drawn.
    closeRouting();
    send(PRESS, *value);
  } else if (mappedInput.wasReleased(Button::Confirm) || mappedInput.wasReleased(Button::Back) ||
             meant == Meaning::Close) {
    RenderLock lock;
    closeRouting();
    send(CLOSE_PANEL);
  } else if (meant == Meaning::Next || button.next) {
    RenderLock lock;
    send(TURN_PANEL, 1);
  } else if (meant == Meaning::Previous || button.prev) {
    RenderLock lock;
    send(TURN_PANEL, 0);
  }
}

bool BookActivity::followLink() {
  int x = 0;
  int y = 0;
  if (!SETTINGS.touchReaderControls || !mappedInput.wasScreenTapped(x, y)) return false;
  RenderLock lock;
  if (!page || !isShown) return false;
  const auto space = margins();
  const auto* link = EpubReaderUtils::linkAtPoint(page->links, x, y, space.left, space.top);
  if (!link) return false;
  const std::string target = link->href;
  if (!ps_reader_follow(reader, host(), bytes(target), target.size())) return false;
  learn();
  haptic_feedback::touchAction();
  isShown = false;
  requestUpdate();
  return true;
}

// Also for a remote control. Turns that come while a page is drawn are made one after the other.
bool BookActivity::pageTurn(const bool forward) {
  queued = std::clamp(queued + (forward ? 1 : -1), -MAX_QUEUED, MAX_QUEUED);
  return true;
}

void BookActivity::turnQueued() {
  if (queued == 0) return;
  RenderLock lock(RenderLock::Mode::Try);
  if (!lock.ownsLock() || !isShown) return;
  const bool forward = queued > 0;
  queued -= forward ? 1 : -1;
  readerSession.noteTurn(forward, send(TURN, forward));
}

bool BookActivity::remoteShortcut(const bool menu) {
  if (!menu || !reader || ended) return false;
  RenderLock lock;
  queued = 0;
  closeRouting();
  return send(OPEN_PANEL);
}

bool BookActivity::isPressed() const {
  using Button = MappedInputManager::Button;
  for (const auto button : {Button::Back, Button::Confirm, Button::Left, Button::Right, Button::Up, Button::Down}) {
    if (mappedInput.isPressed(button)) return true;
  }
  float x = 0;
  float y = 0;
  return isTouchingButton() || gpio.isTouchHeldAt(x, y);
}

// What can be done before the next page is asked for.
void BookActivity::rest() {
  if (queued != 0 || isPressed()) return;
  RenderLock lock(RenderLock::Mode::Try);
  if (!lock.ownsLock() || !isShown) return;
  if (radioStopped && !busy) {
    radioStopped = false;
    bleturner::afterPaint();
  }
  if (bleturner::holdsHeap() || !hasMemory()) {
    busy = false;
    return;
  }
  // Pictures need the memory of the screen while their size is found out, and leave it empty.
  const uint32_t loans = renderer.frameBufferLoanCount();
  if (send(IDLE)) return;
  if (renderer.frameBufferLoanCount() != loans) {
    requestUpdate();
  } else if (!busy) {
    warmNext();
  }
}

bool BookActivity::skipLoopDelay() { return busy && covered == NOTHING; }

// The glyphs of the next page are read from the card before it is turned.
void BookActivity::warmNext() {
  if (std::exchange(isWarm, true) || !section || scene.kind != PAGE) return;
  const int next = scene.page + 1;
  auto* fonts = renderer.getFontCacheManager();
  if (!fonts || next >= section->pageCount) return;
  const auto following = section->loadPage(next);
  if (!following) return;
  auto scope = fonts->createPrewarmScope(true);
  following->render(renderer, SETTINGS.getReaderFontId(), 0, 0);
  scope.endScanAndPrewarm();
}

void BookActivity::onReturnFromEndOfBook() {
  RenderLock lock;
  send(RETURN_FROM_END);
}

void BookActivity::onEndOfBookRendered() { ps_reader_keep(reader, host()); }

ScreenshotInfo BookActivity::getScreenshotInfo() const {
  ScreenshotInfo info;
  info.readerType = ScreenshotInfo::ReaderType::Epub;
  snprintf(info.title, sizeof(info.title), "%s", getBookTitle().c_str());
  info.spineIndex = chapter;
  info.currentPage = scene.page + 1;
  info.totalPages = scene.total;
  info.progressPercent = info.endProgressPercent = ended ? 100 : scene.percent;
  return info;
}

BookActivity::Margins BookActivity::margins() const {
  Margins space{};
  renderer.getOrientedViewableTRBL(&space.top, &space.right, &space.bottom, &space.left);
  for (int* side : {&space.top, &space.right, &space.bottom, &space.left}) *side += SETTINGS.screenMargin;
  const int status = UITheme::getReaderStatusBarHeight();
  const bool hasText = SETTINGS.statusBarSpec().textLaneVisible(true);
  space.bottom += hasText ? std::max(0, status - UITheme::getStatusBarOffsetY(renderer)) : status;
  return space;
}

ReaderRenderSpec BookActivity::spec() const {
  const auto space = margins();
  return SETTINGS.readerRenderSpec(renderer.getScreenWidth() - space.left - space.right,
                                   renderer.getScreenHeight() - space.top - space.bottom);
}

void BookActivity::sayWaiting() {
  if (!isWaiting || hasSaidSo || !renderer.hasFrameBuffer()) return;
  hasSaidSo = true;
  GUI.drawPopup(renderer, tr(STR_INDEXING));
  pagesUntilFullRefresh = 1;
}

void BookActivity::renderBook() {
  if (!reader) {
    renderer.clearScreen();
    GUI.drawPopup(renderer, failure.c_str());
    return;
  }
  bleturner::settleStart();
  isWaiting = true;
  hasSaidSo = false;
  waitingSince = millis();
  ps_reader_prepare(reader, host(), &scene);
  isWaiting = false;
  isShown = true;
  learn();
  // The base class shows the end.
  if (scene.kind == END) return requestUpdate();

  if (covered == NOTHING && scene.kind == PAGE) {
    signs::clear();
    showPage();
  } else {
    signs::clear();
    if (covered == PART && scene.kind == PAGE) {
      renderer.setDitherImagesInBw(true);
      drawPage();
      renderer.setDitherImagesInBw(false);
      renderUi();
    } else {
      paint();
    }
    const bool clean = std::exchange(forcedRefreshPending, false);
    renderer.displayBuffer(clean ? HalDisplay::HALF_REFRESH : HalDisplay::FAST_REFRESH);
  }
  isWarm = false;
  ps_reader_keep(reader, host());
  markPageRendered();
}

void BookActivity::drawText() {
  const auto space = margins();
  EpubReaderUtils::renderPage(renderer, *page, SETTINGS.getReaderFontId(), space.left, space.top);
}

void BookActivity::drawStatus() {
  const auto bar = SETTINGS.statusBarSpec();
  std::string title;
  if (bar.titleMode == CrossPointSettings::STATUS_BAR_TITLE::BOOK_TITLE) {
    title = epub->getTitle();
  } else if (bar.titleMode == CrossPointSettings::STATUS_BAR_TITLE::CHAPTER_TITLE) {
    // It is on the card, and a page is drawn several times.
    if (std::exchange(titleChapter, chapter) != chapter) {
      const int at = epub->getTocIndexForSpineIndex(chapter);
      chapterTitle = at < 0 ? epub->getTitle() : epub->getTocItem(at).title;
    }
    title = chapterTitle;
  }
  GUI.drawStatusBar(renderer, scene.percent, scene.page + 1, scene.total, title, 0, 0, true, false,
                    section && section->isBuilding());
}

void BookActivity::drawPage() {
  renderer.clearScreen();
  drawText();
  drawStatus();
}

// As CrossPoint does it for the screen of Picco: one wave for the black and the grays of a text, and another way for a
// page with pictures, which needs all four shades.
void BookActivity::showPage() {
  const ReaderUtils::ReaderRefreshScope readerRefresh;
  ImageBlock::clearRenderFailures();
  auto glyphs = renderer.getFontCacheManager()->createPrewarmScope();
  const auto space = margins();
  page->render(renderer, SETTINGS.getReaderFontId(), space.left, space.top);
  drawStatus();
  glyphs.endScanAndPrewarm();

  const size_t size = static_cast<size_t>(renderer.getDisplayWidthBytes()) * renderer.getDisplayHeight();
  const auto canShow = [&](const HalDisplay::GrayscaleMode mode) {
    const auto able = renderer.grayscaleCapabilities(mode);
    if (!able.supported() || !able.stripUploads) return false;
    if (!planes) planes = HalMemory::allocatePsram(2 * size);
    return planes != nullptr;
  };
  const bool pictures = page->hasImages() && SETTINGS.imageRendering != CrossPointSettings::IMAGES_DISPLAY_BW &&
                        canShow(HalDisplay::GrayscaleMode::Absolute);
  const bool grays = pictures || (SETTINGS.textAntiAliasing && canShow(HalDisplay::GrayscaleMode::Overlay));
  renderer.setDitherImagesInBw(!pictures);
  display.setOverlayFullTone(pictures);

  forcedRefreshPending = false;
  const auto refresh = pagesUntilFullRefresh <= 1 ? HalDisplay::HALF_REFRESH : HalDisplay::FAST_REFRESH;
  if (pictures && page->hasImagesNeedingDecode()) {
    // The text can be read while the pictures are decoded.
    renderer.clearScreen();
    page->renderWithImagePlaceholders(renderer, SETTINGS.getReaderFontId(), space.left, space.top);
    drawStatus();
    renderer.displayBuffer(HalDisplay::FAST_REFRESH);
  }
  drawPage();
  if (!grays || (pictures && !renderer.displayGrayscaleBase(HalDisplay::GrayscaleMode::Absolute, refresh))) {
    ReaderUtils::displayWithRefreshCycle(renderer, pagesUntilFullRefresh);
  } else {
    if (pictures) {
      pagesUntilFullRefresh = 1;
    } else {
      ReaderUtils::displayBaseWithRefreshCycle(renderer, pagesUntilFullRefresh);
    }
    showGrays(pictures, planes.get(), planes.get() + size);
  }
  renderer.setDitherImagesInBw(false);
  display.setOverlayFullTone(false);
  ImageBlock::releaseRenderCache();
}

void BookActivity::showGrays(const bool pictures, uint8_t* low, uint8_t* high) {
  const int rows = renderer.getDisplayHeight();
  const auto drawPlane = [&] {
    renderer.clearScreen(pictures ? 0xFF : 0x00);
    drawText();
    if (pictures) drawStatus();
    renderer.endStripTarget();
  };
  renderer.setRenderMode(GfxRenderer::GRAYSCALE_LSB);
  if (page->hasImages()) {
    renderer.beginStripTarget(low, 0, rows);
    drawPlane();
    renderer.setRenderMode(GfxRenderer::GRAYSCALE_MSB);
    renderer.beginStripTarget(high, 0, rows);
  } else {
    renderer.beginGrayPairTarget(low, high, rows);
  }
  drawPlane();
  renderer.waitRefreshComplete();
  renderer.writeGrayscalePlaneStrip(true, low, 0, rows);
  renderer.writeGrayscalePlaneStrip(false, high, 0, rows);
  renderer.displayGrayBuffer();
  renderer.setRenderMode(GfxRenderer::BW);
  renderer.cleanupGrayscaleWithFrameBuffer();
}

}  // namespace paperside
