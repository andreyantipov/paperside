#include "Link.h"

#include <BlePageTurner.h>
#include <GfxRenderer.h>
#include <HalStorage.h>
#include <I18n.h>
#include <Logging.h>
#include <Preferences.h>
#include <esp_mac.h>
#include <esp_random.h>
#include <strings.h>

#include <algorithm>
#include <memory>
#include <utility>

#include "CrossPointSettings.h"
#include "CrossPointState.h"
#include "SdCardFontSystem.h"
#include "Radio.h"
#include "WebServer.h"
#include "WifiCredentialStore.h"
#include "activities/ActivityManager.h"
#include "components/UITheme.h"
#include "network/FirmwareFlasher.h"
#include "paperside/util/Rest.h"

// The crate `sync-app` decides which networks there are.
extern "C" {
void* ps_networks_new();
void ps_networks_free(void* networks);
bool ps_networks_update(void* networks, bool inviting, bool busy);
void ps_networks_question(void* networks, bool throughOwn);
}

namespace {

constexpr char NAME[] = "paperside";
constexpr char KNOWN[] = "phoneKnown";
constexpr char OFF[] = "syncOff";
// Encrypted connections need most of it. In internal memory: writing to the flash turns the other one off.
constexpr uint32_t STACK = 16 * 1024;
// Longer than any page takes, and shorter than the app waits for an answer.
constexpr uint32_t TURN_TIME = 5'000;

SemaphoreHandle_t turn() {
  static StaticSemaphore_t memory;
  static SemaphoreHandle_t mutex = xSemaphoreCreateMutexStatic(&memory);
  return mutex;
}

bool isPast(const uint32_t time) { return static_cast<int32_t>(millis() - time) >= 0; }

// FAT does not tell capital letters from small ones.
bool isWithin(const std::string& path, const std::string& folder) {
  return strncasecmp(path.c_str(), folder.c_str(), folder.size()) == 0 &&
         (path.size() == folder.size() || path[folder.size()] == '/');
}

bool hasFonts(const std::string& path) {
  for (const char* folder : {SdCardFontRegistry::FONTS_DIR_VISIBLE, SdCardFontRegistry::FONTS_DIR_HIDDEN}) {
    if (isWithin(path, folder)) return true;
  }
  return false;
}

}  // namespace

namespace paperside {

bool Link::Place::put() const {
  // With its pages ready the reader would go by the number of the page, which means nothing on an iPhone.
  return (!Storage.exists(pages.c_str()) || Storage.remove(pages.c_str())) &&
         Storage.replaceFile(part.c_str(), file.c_str());
}

std::string Link::networkName() {
  uint8_t mac[6] = {};
  esp_read_mac(mac, ESP_MAC_WIFI_STA);
  char name[20];
  snprintf(name, sizeof(name), "Paperside %02X%02X", mac[4], mac[5]);
  return name;
}

bool Link::isOn() const {
  if (!on) {
    Preferences store;
    store.begin(NAME, false);
    on = !store.getBool(OFF, false);
    store.end();
  }
  // Bluetooth and Wi-Fi do not fit into the memory together.
  return *on && !SETTINGS.ble.enabled;
}

void Link::setOn(const bool next) {
  if (next && SETTINGS.ble.enabled) {
    bleturner::switchOff();
    SETTINGS.ble.enabled = 0;
    SETTINGS.saveToFile();
  }
  if (on != next) {
    on = next;
    Preferences store;
    store.begin(NAME, false);
    store.putBool(OFF, !next);
    store.end();
  }
  lastQuestion = 0;
  nextStart = millis();
}

bool Link::isKnown() {
  Preferences store;
  store.begin(NAME, false);
  const bool known = store.getBool(KNOWN, false);
  store.end();
  return known;
}

const std::string& Link::networkPassword() {
  // The iPhone remembers it, so it is made once and stays.
  static const std::string password = [] {
    constexpr char STORED[] = "linkPassword";
    Preferences store;
    store.begin(NAME, false);
    std::string value = store.getString(STORED, "").c_str();
    if (value.size() < 8) {
      // Without letters and digits that look alike.
      constexpr char LETTERS[] = "abcdefghjkmnpqrstuvwxyz23456789";
      value.clear();
      for (int i = 0; i < 12; ++i) value += LETTERS[esp_random() % (sizeof(LETTERS) - 1)];
      store.putString(STORED, value.c_str());
    }
    store.end();
    return value;
  }();
  return password;
}

void Link::beginTurn() {
  // A mutex goes to whoever asks first, and the main loop would always be that one.
  for (int i = 0; waiting.load() > 0 && i < 20; ++i) delay(1);
  xSemaphoreTake(turn(), portMAX_DELAY);
}

void Link::endTurn() { xSemaphoreGive(turn()); }

void Link::update(const bool pageShown) {
  pageWasShown |= pageShown;
  {
    std::lock_guard<std::mutex> lock(readingMutex);
    if (!APP_STATE.openEpubPath.empty()) readingPath = APP_STATE.openEpubPath;
  }
  if (finished.exchange(false)) {
    task = nullptr;
    nextStart = millis() + 10'000;
  }
  if (restartAt != 0 && isPast(restartAt)) {
    // Every screen saves what it has when it closes.
    if (activityManager.isForegroundHomeShown()) ESP.restart();
    if (!leaving) activityManager.goHome();
    leaving = true;
  }
  if (changedSettings) {
    changedSettings = false;
    RenderLock lock;
    I18N.setLanguage(static_cast<Language>(SETTINGS.language));
    UITheme::getInstance().reload();
    sdFontSystem.ensureLoaded(renderer);
    reopenBook = refreshHome = true;
  }
  if (!activityManager.isReaderActivity()) reopenBook = false;
  if (reopenBook && activityManager.isForegroundReader() && !APP_STATE.openEpubPath.empty()) {
    reopenBook = false;
    activityManager.goToReader(std::string(APP_STATE.openEpubPath));
  }
  if (refreshHome && activityManager.isForegroundHomeShown()) {
    refreshHome = false;
    activityManager.goHome();
  }
  if (!offered && open && activityManager.isForegroundHomeShown()) {
    offered = true;
    if (!isKnown()) activityManager.goToFileTransfer();
  }
  const bool wanted = pageWasShown && !paused && isOn();
  if (wanted && !task && isPast(nextStart)) start();
  if (!wanted && task) stop();
}

bool Link::isNeededBy(const std::string_view screen) {
  constexpr std::string_view SCREENS[] = {
      "BleSettings",      "Boot",         "CalibreConnect", "ClockSync",    "Crash",
      "CrossPointWebServer", "DessenApp", "FontDownload",   "KOReaderAuth", "KOReaderSync",
      "NetworkModeSelection", "OpdsBookBrowser", "OtaUpdate", "PapersidePlace", "PluginCatalog", "PluginHubInstall",
      "SdFirmwareUpdate", "Sleep",        "UsbDrive",       "WifiSelection",
  };
  return std::find(std::begin(SCREENS), std::end(SCREENS), screen) != std::end(SCREENS);
}

void Link::beforeScreenChange(const bool nextNeedsIt) {
  // The next one reads everything anew.
  refreshHome = false;
  paused = nextNeedsIt;
  if (paused) stop();
}

void Link::screenClosed() {
  if (place.file.empty()) return;
  if (!place.put()) LOG_ERR("LINK", "The place was not saved");
  place = {};
}

void Link::start() {
  stopping = false;
  const auto body = [](void* self) {
    static_cast<Link*>(self)->run();
    static_cast<Link*>(self)->finished = true;
    vTaskDelete(nullptr);
  };
  if (xTaskCreatePinnedToCore(body, "link", STACK, this, 1, &task, 0) != pdPASS) {
    LOG_ERR("LINK", "No memory for the task");
    task = nullptr;
    nextStart = millis() + 10'000;
  }
}

void Link::stop() {
  if (!task) return;
  stopping = true;
  // The server gives up whatever waits for a turn, so this ends while the main loop has its own.
  while (!finished.exchange(false)) delay(5);
  task = nullptr;
  nextStart = millis();
}

void Link::run() {
  std::unique_ptr<WebServer> server;
  if (radio::start(NAME)) {
    server = std::make_unique<WebServer>();
    if (server->begin()) {
      WIFI_STORE.loadFromFile();
      networks = ps_networks_new();
      open = true;
      bool known = isKnown();
      uint32_t lastLook = 0;
      while (!stopping) {
        if (millis() - lastLook >= 200) {
          lastLook = millis();
          ownNetwork = ps_networks_update(networks, inviting, isBusy());
        }
        if (!server->handleClient()) delay(10);
        if (!known && lastQuestion != 0) {
          known = true;
          Preferences store;
          store.begin(NAME, false);
          store.putBool(KNOWN, true);
          store.end();
        }
      }
      open = false;
      ps_networks_free(std::exchange(networks, nullptr));
    }
  }
  server.reset();
  if (ownNetwork.exchange(false)) ps_radio_close();
  radio::stop();
  LOG_DBG("LINK", "Closed, %u bytes of the stack were never used", uxTaskGetStackHighWaterMark(nullptr));
}

// Another network can have the same numbers, but then this one is closed.
bool Link::isInOwnNetwork(const uint32_t address) const { return ownNetwork && radio::isOwn(address); }

void Link::noteQuestion(const uint32_t address) {
  lastQuestion = millis();
  if (networks) ps_networks_question(networks, isInOwnNetwork(address));
}

Link::Hold Link::hold(const std::string* path) {
  ++waiting;
  bool mine = false;
  for (const uint32_t since = millis(); !mine && !stopping && millis() - since < TURN_TIME;) {
    mine = xSemaphoreTake(turn(), pdMS_TO_TICKS(20)) == pdTRUE;
  }
  --waiting;
  if (!mine) return Hold::Busy;

  heldOpenBook = false;
  heldFonts = path && hasFonts(*path);
  if (activityManager.isReaderActivity()) {
    // While a book opens, its name is not known yet.
    const std::string& book = APP_STATE.openEpubPath;
    const bool unknown = path && book.empty();
    heldOpenBook = path && !unknown && isWithin(book, *path);
    if (unknown || heldFonts || (heldOpenBook && !activityManager.isForegroundReader())) {
      endTurn();
      return Hold::Busy;
    }
  }
  drawing.emplace();
  if (heldFonts) sdFontSystem.releaseForStorage(renderer);
  return heldOpenBook ? Hold::Open : Hold::Held;
}

void Link::release() {
  if (heldFonts) {
    sdFontSystem.markRegistryDirty();
    sdFontSystem.ensureLoaded(renderer);
  }
  drawing.reset();
  endTurn();
}

bool Link::replacePlace(const std::string& pages, const std::string& part, const std::string& file) {
  const Place next{pages, part, file};
  if (!heldOpenBook) {
    refreshHome = true;
    return next.put();
  }
  // The reader has the pages open, and would write its own place over this one.
  place = next;
  reopenBook = true;
  return true;
}

void Link::receiving(const bool comes) {
  // Only a word about it, so nothing waits for the turn if Picco is busy.
  if (hold(nullptr) == Hold::Busy) return;
  if (comes) {
    GUI.drawPopup(renderer, "Receiving the update");
  } else {
    activityManager.requestUpdate();
  }
  release();
}

const char* Link::install(const std::string& firmware) {
  rest::beginUpdate(renderer);
  const auto progress = [](const size_t done, const size_t all, void* self) {
    auto& link = *static_cast<Link*>(self);
    link.noteTransfer();
    if (all > 0) rest::showUpdate(link.renderer, static_cast<unsigned>(static_cast<uint64_t>(done) * 100 / all));
  };
  const auto result = firmware_flash::flashFromSdPath(firmware.c_str(), progress, this);
  using Result = firmware_flash::Result;
  if (result == Result::OK) {
    // The answer still has to reach the iPhone.
    restartAt = millis() + 2000;
    return nullptr;
  }
  LOG_ERR("LINK", "No update: %s", firmware_flash::resultName(result));
  // The dark screen would shine through.
  renderer.promoteNextRefresh(HalDisplay::HALF_REFRESH);
  activityManager.requestUpdate();
  if (result == Result::BAD_CHIP || result == Result::WRONG_BOARD) return "This firmware is for another reader";
  if (result == Result::ERASE_FAIL || result == Result::WRITE_FAIL || result == Result::OTADATA_FAIL) {
    return "Picco could not save the update";
  }
  return "The update is damaged";
}

std::string Link::reading() {
  std::lock_guard<std::mutex> lock(readingMutex);
  return readingPath;
}

}  // namespace paperside
