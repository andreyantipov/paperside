#include "Link.h"

#include <ESPmDNS.h>
#include <GfxRenderer.h>
#include <HalPowerManager.h>
#include <HalStorage.h>
#include <I18n.h>
#include <Logging.h>
#include <Preferences.h>
#include <WiFi.h>
#include <esp_mac.h>
#include <esp_netif.h>
#include <esp_random.h>
#include <strings.h>

#include <algorithm>
#include <memory>
#include <vector>

#include "CrossPointSettings.h"
#include "CrossPointState.h"
#include "SdCardFontSystem.h"
#include "WebServer.h"
#include "WifiCredentialStore.h"
#include "activities/ActivityManager.h"
#include "components/UITheme.h"
#include "network/FirmwareFlasher.h"

namespace {

constexpr char NAME[] = "paperside";
constexpr char KNOWN[] = "phoneKnown";
// Encrypted connections need most of it. In internal memory: writing to the flash turns the other one off.
constexpr uint32_t STACK = 16 * 1024;
constexpr int CHANNEL = 6;
constexpr uint32_t JOIN_TIME = 12'000;
constexpr uint32_t FIRST_PAUSE = 30'000;
constexpr uint32_t LONGEST_PAUSE = 5 * 60'000;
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

// Goes through the networks it knows, the strongest first.
class Joining {
 public:
  // `mayLook` is false while looking around would take the radio away from a book on its way.
  void update(const bool mayLook) {
    if (WiFi.status() == WL_CONNECTED) {
      if (state != State::Joined) {
        LOG_INF("LINK", "Joined %s: %s", WiFi.SSID().c_str(), WiFi.localIP().toString().c_str());
        WIFI_STORE.setLastConnectedSsid(WiFi.SSID().c_str());
      }
      state = State::Joined;
      pause = FIRST_PAUSE;
      return;
    }
    switch (state) {
      case State::Joined:
        LOG_INF("LINK", "Lost the network");
        state = State::Resting;
        next = millis();
        return;
      case State::Resting:
        if (!isPast(next) || !mayLook) return;
        if (WIFI_STORE.getCredentialCount() == 0) return rest(FIRST_PAUSE);
        WiFi.scanDelete();
        if (WiFi.scanNetworks(true) == WIFI_SCAN_FAILED) return rest(pause);
        state = State::Looking;
        return;
      case State::Looking: {
        const int16_t count = WiFi.scanComplete();
        if (count == WIFI_SCAN_RUNNING) return;
        found.clear();
        for (int16_t i = 0; i < count; ++i) {
          const std::string ssid = WiFi.SSID(i).c_str();
          const bool listed = std::find(found.begin(), found.end(), ssid) != found.end();
          if (!listed && WIFI_STORE.hasSavedCredential(ssid)) found.push_back(ssid);
        }
        WiFi.scanDelete();
        return joinNext();
      }
      case State::Trying:
        if (isPast(next)) {
          WiFi.disconnect(false);
          joinNext();
        }
        return;
    }
  }

  bool isJoined() const { return state == State::Joined; }
  // Nothing that it knows is here.
  bool isAlone() const { return state == State::Resting; }

  // The app or the settings have a new one.
  void lookNow() {
    if (state == State::Resting) next = millis();
  }

 private:
  enum class State { Resting, Looking, Trying, Joined };

  void joinNext() {
    while (!found.empty()) {
      // A scan lists the strongest first.
      const auto known = WIFI_STORE.findCredential(found.front());
      found.erase(found.begin());
      if (!known) continue;
      WiFi.begin(known->ssid.c_str(), known->password.empty() ? nullptr : known->password.c_str());
      state = State::Trying;
      next = millis() + JOIN_TIME;
      return;
    }
    rest(pause);
    pause = std::min(pause * 2, LONGEST_PAUSE);
  }

  void rest(const uint32_t time) {
    state = State::Resting;
    next = millis() + time;
  }

  State state = State::Resting;
  uint32_t next = 0;
  uint32_t pause = FIRST_PAUSE;
  std::vector<std::string> found;
};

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
  // Bluetooth and Wi-Fi do not fit into the memory together.
  const bool wanted = pageWasShown && !paused && !SETTINGS.ble.enabled;
  if (wanted && !task && isPast(nextStart)) start();
  if (!wanted && task) stop();
}

bool Link::isNeededBy(const std::string_view screen) {
  constexpr std::string_view SCREENS[] = {
      "BleSettings",      "Boot",         "CalibreConnect", "ClockSync",    "Crash",
      "CrossPointWebServer", "DessenApp", "FontDownload",   "KOReaderAuth", "KOReaderSync",
      "NetworkModeSelection", "OpdsBookBrowser", "OtaUpdate", "PluginCatalog", "PluginHubInstall",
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
  if (startRadio()) {
    server = std::make_unique<WebServer>();
    if (server->begin()) {
      open = true;
      Joining joining;
      WIFI_STORE.loadFromFile();
      size_t networks = WIFI_STORE.getCredentialCount();
      bool known = isKnown();
      uint32_t lastLook = 0;
      while (!stopping) {
        if (millis() - lastLook >= 200) {
          lastLook = millis();
          phones = ownNetwork ? WiFi.softAPgetStationNum() : 0;
          if (const size_t count = WIFI_STORE.getCredentialCount(); count != networks) {
            networks = count;
            joining.lookNow();
          }
          joining.update(!isBusy());
          // In a network that both know, a second one would only draw the iPhone away from the internet.
          if (joining.isAlone() && !ownNetwork) openOwnNetwork();
          if (joining.isJoined() && ownNetwork) closeOwnNetwork();
        }
        if (!server->handleClient()) {
          delay(10);
        } else if (!known) {
          known = true;
          Preferences store;
          store.begin(NAME, false);
          store.putBool(KNOWN, true);
          store.end();
        }
      }
    }
  }
  open = false;
  server.reset();
  stopRadio();
  LOG_DBG("LINK", "Closed, %u bytes of the stack were never used", uxTaskGetStackHighWaterMark(nullptr));
}

bool Link::startRadio() {
  // The radio does not start well at the low speed of an idle reader.
  HalPowerManager::Lock fullSpeed;
  WiFi.persistent(false);
  WiFi.setAutoReconnect(false);
  if (!WiFi.mode(WIFI_STA)) {
    LOG_ERR("LINK", "The radio did not start");
    return false;
  }
  if (MDNS.begin(NAME)) {
    MDNS.addService("http", "tcp", 80);
  } else {
    LOG_ERR("LINK", "The name was not announced");
  }
  return true;
}

void Link::stopRadio() {
  if (ownNetwork) closeOwnNetwork();
  MDNS.end();
  WiFi.scanDelete();
  WiFi.disconnect(false);
  WiFi.mode(WIFI_OFF);
}

void Link::openOwnNetwork() {
  if (!WiFi.softAP(networkName().c_str(), networkPassword().c_str(), CHANNEL, 0, 4, false, WIFI_AUTH_WPA2_PSK)) {
    LOG_ERR("LINK", "The network did not open");
    return;
  }
  ownNetwork = true;
  WiFi.setSleep(false);
  // With a router in this network, the iPhone would send everything here and lose the internet.
  esp_netif_t* network = esp_netif_get_handle_from_ifkey("WIFI_AP_DEF");
  uint8_t router = 0;
  esp_netif_dhcps_stop(network);
  if (esp_netif_dhcps_option(network, ESP_NETIF_OP_SET, ESP_NETIF_ROUTER_SOLICITATION_ADDRESS, &router,
                             sizeof(router)) != ESP_OK) {
    LOG_ERR("LINK", "The network still names a router");
  }
  esp_netif_dhcps_start(network);
  // The one name that iOS asks for to see whether a network works. Every other name has to come from elsewhere.
  names.setErrorReplyCode(DNSReplyCode::Refused);
  names.start(53, "captive.apple.com", WiFi.softAPIP());
  LOG_INF("LINK", "Open as %s: %s", networkName().c_str(), WiFi.softAPIP().toString().c_str());
}

void Link::closeOwnNetwork() {
  ownNetwork = false;
  phones = 0;
  names.stop();
  WiFi.softAPdisconnect(true);
  // The radio may rest between two beacons of the network that Picco is in.
  WiFi.setSleep(true);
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

const char* Link::install(const std::string& firmware) {
  GUI.drawPopup(renderer, "Installing the update");
  const auto progress = [](size_t, size_t, void* self) { static_cast<Link*>(self)->noteTransfer(); };
  const auto result = firmware_flash::flashFromSdPath(firmware.c_str(), progress, this);
  using Result = firmware_flash::Result;
  if (result == Result::OK) {
    // The answer still has to reach the iPhone.
    restartAt = millis() + 2000;
    return nullptr;
  }
  LOG_ERR("LINK", "No update: %s", firmware_flash::resultName(result));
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
