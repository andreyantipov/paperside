#include "WebServer.h"

#include <HalFrontlight.h>
#include <HalStorage.h>
#include <I18n.h>
#include <Logging.h>
#include <WiFi.h>

#include <cstring>
#include <string>
#include <utility>
#include <vector>

#include "CrossPointSettings.h"
#include "Encryption.h"
#include "Link.h"
#include "OpdsServerStore.h"
#include "SdCardFontSystem.h"
#include "SettingsList.h"
#include "WifiCredentialStore.h"
#include "network/ProtectedPaths.h"
#include "paperside/components/Surface.h"
#include "paperside/util/RustText.h"
#include "util/DictionaryRegistry.h"

using paperside::bytes;
using paperside::text;
using paperside::view;

// The other half of ../../src/device/webserver.rs.
extern "C" {
// Of ../../src/device/turn.rs.
void ps_turn_end();

struct PsSetting {
  PsText key, name, category;
  PsText text;
  const PsText* options;
  size_t optionCount;
  int32_t value, min, max, step;
  // The longest text in bytes, or -1.
  int32_t most;
  uint8_t kind;
  bool locked;
};

using PsEach = bool (*)(void* context, const uint8_t* name, size_t length, uint64_t size, bool folder, bool hidden);
// `handle` stands for the setting in ps_set_setting, during this call only.
using PsEachSetting = void (*)(void* context, const void* handle, const PsSetting* setting);
using PsEachNetwork = void (*)(void* context, const uint8_t* ssid, size_t length, bool hasPassword);
struct PsCatalog {
  PsText name, url, username, password;
};
using PsEachCatalog = void (*)(void* context, const PsCatalog* catalog);

void* ps_server_start();
bool ps_server_poll(void* server);
void ps_server_stop(void* server);
}

namespace {

enum Kind : uint8_t { TOGGLE, CHOICE, NUMBER, TEXT };

// The file that the server reads or writes; it opens one at a time.
HalFile file;
size_t written = 0;
constexpr size_t SAVE_EVERY = 1024 * 1024;

char* textValue(const SettingInfo& setting) {
  return reinterpret_cast<char*>(&SETTINGS) + setting.stringOffset;
}

bool isShown(const SettingInfo& setting) {
  if (!setting.key || setting.webHidden || setting.category == StrId::STR_NONE_OPT) return false;
  switch (setting.type) {
    case SettingType::TOGGLE:
    case SettingType::VALUE:
      return setting.valuePtr != nullptr;
    case SettingType::ENUM:
      return setting.valuePtr || (setting.valueGetter && setting.valueSetter);
    case SettingType::STRING:
      // A password is never shown.
      return !setting.obfuscated && (setting.stringGetter || setting.stringMaxLen > 0);
    default:
      return false;
  }
}

void describe(const SettingInfo& setting, const PsEachSetting each, void* context) {
  const std::string key = setting.key;
  const std::string name = I18N.get(setting.nameId);
  const std::string category = I18N.get(setting.category);
  std::string value;
  std::vector<std::string> labels;
  std::vector<PsText> options;
  PsSetting shown{view(key), view(name), view(category), {}, nullptr, 0, 0, 0, 0, 0, -1, TOGGLE, isSetBySwitch(setting)};
  if (setting.type == SettingType::STRING) {
    shown.kind = TEXT;
    value = setting.stringGetter ? setting.stringGetter() : std::string(textValue(setting));
    shown.text = view(value);
    // A setter takes care of the length itself.
    if (!setting.stringSetter) shown.most = static_cast<int32_t>(setting.stringMaxLen) - 1;
  } else {
    shown.value = setting.valuePtr ? SETTINGS.*(setting.valuePtr) : setting.valueGetter();
  }
  if (setting.type == SettingType::VALUE) {
    shown.kind = NUMBER;
    shown.min = setting.valueRange.min;
    shown.max = setting.valueRange.max;
    shown.step = setting.valueRange.step;
  }
  if (setting.type == SettingType::ENUM) {
    const auto ids = setting.enumLabels();
    labels = setting.enumStringValues;
    const bool offOrOn =
        labels.empty() && ids.size() == 2 && ids[0] == StrId::STR_STATE_OFF && ids[1] == StrId::STR_STATE_ON;
    if (!offOrOn) {
      shown.kind = CHOICE;
      if (labels.empty()) {
        for (const auto id : ids) labels.emplace_back(I18N.get(id));
      }
      for (const auto& label : labels) options.push_back(view(label));
      shown.options = options.data();
      shown.optionCount = options.size();
    }
  }
  each(context, &setting, &shown);
}

// The rest is looked up when it is needed, or the main loop takes care of it.
void applyLight(const SettingInfo& setting) {
  using S = CrossPointSettings;
  if (setting.valuePtr == &S::frontlightBrightness) Frontlight.setBrightness(SETTINGS.frontlightBrightness);
  if (setting.valuePtr == &S::frontlightWarmth) Frontlight.setWarmth(SETTINGS.frontlightWarmth);
  if (setting.valuePtr == &S::frontlightOn) Frontlight.setOn(SETTINGS.frontlightOn != 0);
}

bool visit(HalFile& entry, const PsEach each, void* context) {
  char name[500];
  const size_t length = entry.getName(name, sizeof(name));
  const bool folder = entry.isDirectory();
  return each(context, reinterpret_cast<const uint8_t*>(name), length, folder ? 0 : entry.fileSize64(), folder,
              protectedpaths::isProtectedName(name));
}

}  // namespace

extern "C" {

bool ps_tick() {
  // Lets the core rest while the other side is silent.
  delay(1);
  return !paperside::link.isStopping();
}

uint8_t ps_hold(const uint8_t* path, const size_t length) {
  const std::string name = text(path, length);
  return static_cast<uint8_t>(paperside::link.hold(length == 0 ? nullptr : &name));
}

// The address has its first number in the lowest byte, as in IPAddress.
void ps_question(const uint32_t address) { paperside::link.noteQuestion(address); }

bool ps_is_in_own_network(const uint32_t address) { return paperside::link.isInOwnNetwork(address); }

void ps_release() { paperside::link.release(); }

bool ps_replace_place(const PsText* pages, const PsText* part, const PsText* file) {
  const auto read = [](const PsText* value) { return text(value->bytes, value->length); };
  return paperside::link.replacePlace(read(pages), read(part), read(file));
}

void ps_receiving(const bool comes) { paperside::link.receiving(comes); }

bool ps_install(const uint8_t* path, const size_t length, const PsOut out, void* context) {
  const char* problem = paperside::link.install(text(path, length));
  if (problem) paperside::send(out, context, problem);
  return problem == nullptr;
}

void ps_apps_changed() { paperside::link.cardChanged(paperside::Link::Change::Apps); }

void ps_texts_changed() { paperside::link.cardChanged(paperside::Link::Change::Texts); }

void ps_reading(const PsOut out, void* context) { paperside::send(out, context, paperside::link.reading()); }

void ps_version(const PsOut out, void* context) { paperside::send(out, context, CROSSPOINT_VERSION); }

uint8_t ps_battery() { return paperside::Surface::battery(); }

void ps_network(const PsOut out, void* context) {
  // The one where a phone finds it.
  const bool joined = WiFi.status() == WL_CONNECTED && !paperside::link.hasOwnNetwork();
  paperside::send(out, context, joined ? std::string(WiFi.SSID().c_str()) : paperside::Link::networkName());
}

void ps_settings(const PsEachSetting each, void* context) {
  std::vector<DictionaryEntry> dictionaries;
  DictionaryRegistry::discover(dictionaries);
  forEachSetting(
      &sdFontSystem.registry(), &dictionaries, [](const char* key) { return key != nullptr; },
      [&](const SettingInfo& setting) {
              if (isShown(setting)) describe(setting, each, context);
      });
}

// The value fits: ../../../webserver/src/documents.rs has checked it.
void ps_set_setting(const void* handle, const int32_t number, const uint8_t* value, const size_t length) {
  const auto& setting = *static_cast<const SettingInfo*>(handle);
  if (setting.type == SettingType::STRING) {
    const std::string next = text(value, length);
    if (setting.stringSetter) {
      setting.stringSetter(next);
    } else if (length < setting.stringMaxLen) {
      memcpy(textValue(setting), next.c_str(), length + 1);
    }
  } else if (setting.valuePtr) {
    SETTINGS.*(setting.valuePtr) = static_cast<uint8_t>(number);
  } else {
    setting.valueSetter(static_cast<uint8_t>(number));
  }
  // Light needs no new page.
  if (setting.valuePtr == &CrossPointSettings::orientation) ps_turn_end();
  if (setting.category == StrId::STR_FRONTLIGHT) return applyLight(setting);
  paperside::link.settingsChanged();
}

void ps_save_settings() { SETTINGS.saveToFile(); }

void ps_networks(const PsEachNetwork each, void* context) {
  for (const auto& network : WIFI_STORE.getCredentialSummaries()) {
    each(context, bytes(network.ssid), network.ssid.size(), network.hasPassword);
  }
}

bool ps_add_network(const uint8_t* ssid, const size_t ssidLength, const uint8_t* password, const size_t length) {
  return WIFI_STORE.addCredential(text(ssid, ssidLength), text(password, length));
}

bool ps_remove_network(const size_t index) {
  const auto ssid = WIFI_STORE.getSsidAt(index);
  return ssid && WIFI_STORE.removeCredential(*ssid);
}

void ps_catalogs(const PsEachCatalog each, void* context) {
  for (const auto& catalog : OPDS_STORE.getServers()) {
    const PsCatalog shown{view(catalog.name), view(catalog.url), view(catalog.username), view(catalog.password)};
    each(context, &shown);
  }
}

bool ps_add_catalog(const PsCatalog* added) {
  const auto read = [](const PsText& value) { return text(value.bytes, value.length); };
  OpdsServer catalog;
  catalog.name = read(added->name);
  catalog.url = read(added->url);
  catalog.username = read(added->username);
  catalog.password = read(added->password);
  return OPDS_STORE.addServer(catalog);
}

bool ps_remove_catalog(const size_t index) { return OPDS_STORE.removeServer(index); }

bool ps_is_protected(const uint8_t* path, const size_t length) {
  return protectedpaths::isProtectedPath(text(path, length).c_str());
}

bool ps_find(const uint8_t* path, const size_t length, const PsEach each, void* context) {
  const std::string name = text(path, length);
  if (!Storage.exists(name.c_str())) return false;
  HalFile entry = Storage.open(name.c_str());
  return entry && visit(entry, each, context);
}

bool ps_list(const uint8_t* path, const size_t length, const PsEach each, void* context) {
  HalFile folder = Storage.open(text(path, length).c_str());
  if (!folder || !folder.isDirectory()) return false;
  for (HalFile entry = folder.openNextFile(); entry; entry = folder.openNextFile()) {
      if (!visit(entry, each, context)) break;
  }
  return true;
}

bool ps_create_folder(const uint8_t* path, const size_t length) { return Storage.mkdir(text(path, length).c_str()); }

bool ps_rename(const uint8_t* from, const size_t fromLength, const uint8_t* to, const size_t toLength) {
  return Storage.rename(text(from, fromLength).c_str(), text(to, toLength).c_str());
}

bool ps_remove_folder(const uint8_t* path, const size_t length) { return Storage.rmdir(text(path, length).c_str()); }

bool ps_replace_file(const uint8_t* part, const size_t partLength, const uint8_t* path, const size_t length) {
  return Storage.replaceFile(text(part, partLength).c_str(), text(path, length).c_str());
}

bool ps_open(const uint8_t* path, const size_t length, const uint8_t mode) {
  const std::string name = text(path, length);
  paperside::link.noteTransfer();
  if (mode == 0) return Storage.openFileForRead("WEB", name, file);
  written = 0;
  if (mode == 2) return Storage.openFileForWrite("WEB", name, file);
  file = Storage.open(name.c_str(), O_WRONLY | O_APPEND);
  return static_cast<bool>(file);
}

bool ps_seek(const uint64_t to) { return file.seek64(to); }

int32_t ps_read(uint8_t* buffer, const size_t length) {
  paperside::link.noteTransfer();
  return file.read(buffer, length);
}

bool ps_write(const uint8_t* bytes, const size_t length) {
  paperside::link.noteTransfer();
  if (file.write(bytes, length) != length) return false;
  // What is only in the memory is lost if the battery is empty.
  written += length;
  if (written >= SAVE_EVERY) {
    file.flush();
    written = 0;
  }
  return true;
}

bool ps_close() { return file.close(); }

}  // extern "C"

namespace paperside {

WebServer::~WebServer() {
  if (!server) return;
  ps_server_stop(server);
  releaseEncryption();
}

bool WebServer::begin() {
  server = ps_server_start();
  if (!server) LOG_ERR("WEB", "Port 80 or 443 is not free");
  if (server) LOG_INF("WEB", "Server started");
  return server != nullptr;
}

bool WebServer::handleClient() { return ps_server_poll(server); }

}  // namespace paperside
