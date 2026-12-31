#include "web_server.h"

#include <ArduinoJson.h>
#include <FsHelpers.h>
#include <HalStorage.h>
#include <I18n.h>
#include <LibraryBuilder.h>
#include <Logging.h>
#include <WiFi.h>

#include <cstring>
#include <optional>
#include <string>
#include <utility>
#include <vector>

#include "ClippingStore.h"
#include "CrossPointSettings.h"
#include "HalPowerManager.h"
#include "OpdsServerStore.h"
#include "SdCardFontSystem.h"
#include "SettingsList.h"
#include "WifiCredentialStore.h"
#include "activities/RenderLock.h"
#include "network/ProtectedPaths.h"
#include "util/BookCacheUtils.h"
#include "util/DictionaryRegistry.h"
#include "util/TaskWatchdog.h"

// The other half of ../src/device/webserver.rs. Text has a length and no terminator.
extern "C" {
using PsOut = bool (*)(void* context, const uint8_t* bytes, size_t length);
using PsEach = bool (*)(void* context, const uint8_t* name, size_t length, uint64_t size, bool folder);

void* ps_server_start();
bool ps_server_poll(void* server);
void ps_server_stop(void* server);
}

namespace {

enum class Document : uint8_t { Status, Settings, Wifi, Catalogs };

std::function<bool()> cancelCheck;
// The file that the server reads or writes; it opens one at a time.
HalFile file;

std::string text(const uint8_t* bytes, const size_t length) {
  return std::string(reinterpret_cast<const char*>(bytes), length);
}

bool isHotspot() { return (WiFi.getMode() & WIFI_MODE_AP) != 0; }

// Collects ArduinoJson's single characters, since each call into Rust copies.
class Writer {
 public:
  Writer(const PsOut out, void* context) : out(out), context(context) {}
  size_t write(const uint8_t c) { return write(&c, 1); }
  size_t write(const uint8_t* bytes, const size_t length) {
    for (size_t i = 0; i < length; ++i) {
      buffer[used++] = bytes[i];
      if (used == sizeof(buffer)) flush();
    }
    return length;
  }
  void flush() {
    if (used > 0) out(context, buffer, used);
    used = 0;
  }

 private:
  PsOut out;
  void* context;
  uint8_t buffer[256];
  size_t used = 0;
};

// A JSON list written one entry at a time, so that no reply needs its whole size in memory.
class List {
 public:
  explicit List(Writer& writer) : writer(writer) { writer.write('['); }
  void add(const JsonDocument& entry) {
    if (entry.overflowed()) {
      complete = false;
      return;
    }
    if (!first) writer.write(',');
    first = false;
    serializeJson(entry, writer);
    resetTaskWatchdogIfSubscribed();
  }
  bool end() {
    writer.write(']');
    return complete;
  }

 private:
  Writer& writer;
  bool first = true;
  bool complete = true;
};

bool writeStatus(Writer& writer) {
  JsonDocument status;
  status["version"] = CROSSPOINT_VERSION;
  status["battery"] = powerManager.getBatteryPercentage();
  status["network"] = isHotspot() ? WiFi.softAPSSID() : WiFi.SSID();
  serializeJson(status, writer);
  return !status.overflowed();
}

const char* textValue(const SettingInfo& setting) {
  return reinterpret_cast<const char*>(&SETTINGS) + setting.stringOffset;
}

bool describe(const SettingInfo& setting, JsonDocument& entry) {
  entry["key"] = setting.key;
  entry["name"] = I18N.get(setting.nameId);
  entry["category"] = I18N.get(setting.category);
  switch (setting.type) {
    case SettingType::TOGGLE:
      if (!setting.valuePtr) return false;
      entry["type"] = "toggle";
      entry["value"] = static_cast<int>(SETTINGS.*(setting.valuePtr));
      return true;
    case SettingType::ENUM: {
      if (setting.valuePtr) {
        entry["value"] = static_cast<int>(SETTINGS.*(setting.valuePtr));
      } else if (setting.valueGetter) {
        entry["value"] = static_cast<int>(setting.valueGetter());
      } else {
        return false;
      }
      const auto labels = setting.enumLabels();
      if (setting.enumStringValues.empty() && labels.size() == 2 && labels[0] == StrId::STR_STATE_OFF &&
          labels[1] == StrId::STR_STATE_ON) {
        entry["type"] = "toggle";
        return true;
      }
      entry["type"] = "enum";
      auto options = entry["options"].to<JsonArray>();
      for (const auto& option : setting.enumStringValues) options.add(option);
      if (setting.enumStringValues.empty()) {
        for (const auto label : labels) options.add(I18N.get(label));
      }
      return true;
    }
    case SettingType::VALUE:
      if (!setting.valuePtr) return false;
      entry["type"] = "value";
      entry["value"] = static_cast<int>(SETTINGS.*(setting.valuePtr));
      entry["min"] = setting.valueRange.min;
      entry["max"] = setting.valueRange.max;
      entry["step"] = setting.valueRange.step;
      return true;
    case SettingType::STRING:
      // Passwords are write-only here, as everywhere in this API.
      if (setting.obfuscated || (!setting.stringGetter && setting.stringMaxLen == 0)) return false;
      entry["type"] = "text";
      entry["value"] = setting.stringGetter ? setting.stringGetter() : std::string(textValue(setting));
      return true;
    default:
      return false;
  }
}

bool isShown(const SettingInfo& setting) {
  return setting.key && !setting.webHidden && setting.category != StrId::STR_NONE_OPT;
}

bool writeSettings(Writer& writer) {
  std::vector<DictionaryEntry> dictionaries;
  DictionaryRegistry::discover(dictionaries);
  List list(writer);
  JsonDocument entry;
  forEachSetting(
      &sdFontSystem.registry(), &dictionaries, [](const char* key) { return key != nullptr; },
      [&](const SettingInfo& setting) {
        entry.clear();
        if (isShown(setting) && describe(setting, entry)) list.add(entry);
      });
  return list.end();
}

using Failure = std::optional<std::string>;

// Returns false if the value does not fit the setting.
bool apply(const SettingInfo& setting, const JsonVariantConst value) {
  if (setting.type == SettingType::STRING) {
    if (setting.obfuscated || !value.is<const char*>()) return false;
    const auto next = value.as<std::string>();
    if (setting.stringSetter) {
      setting.stringSetter(next);
      return true;
    }
    if (next.size() >= setting.stringMaxLen || next.find('\0') != std::string::npos) return false;
    memcpy(const_cast<char*>(textValue(setting)), next.c_str(), next.size() + 1);
    return true;
  }
  if (!value.is<int>()) return false;
  const int next = value.as<int>();
  int min = 0;
  int max = 1;
  if (setting.type == SettingType::ENUM) {
    max = static_cast<int>(setting.enumStringValues.empty() ? setting.enumLabels().size()
                                                            : setting.enumStringValues.size()) -
          1;
  } else if (setting.type == SettingType::VALUE) {
    min = setting.valueRange.min;
    max = setting.valueRange.max;
  } else if (setting.type != SettingType::TOGGLE) {
    return false;
  }
  if (next < min || next > max) return false;
  if (setting.valuePtr) {
    SETTINGS.*(setting.valuePtr) = static_cast<uint8_t>(next);
  } else if (setting.valueSetter) {
    setting.valueSetter(static_cast<uint8_t>(next));
  } else {
    return false;
  }
  return true;
}

Failure changeSettings(const JsonDocument& change) {
  std::vector<DictionaryEntry> dictionaries;
  DictionaryRegistry::discover(dictionaries);
  Failure failure;
  forEachSetting(
      &sdFontSystem.registry(), &dictionaries,
      [&change](const char* key) { return key && !change[key].isUnbound(); },
      [&](const SettingInfo& setting) {
        if (!isShown(setting) || !apply(setting, change[setting.key])) {
          failure = std::string(I18N.get(setting.nameId)) + ": this value cannot be used";
        }
      });
  SETTINGS.saveToFile();
  return failure;
}

bool writeWifi(Writer& writer) {
  List list(writer);
  JsonDocument entry;
  int index = 0;
  for (const auto& network : WIFI_STORE.getCredentialSummaries()) {
    entry.clear();
    entry["index"] = index++;
    entry["ssid"] = network.ssid;
    entry["hasPassword"] = network.hasPassword;
    list.add(entry);
  }
  return list.end();
}

Failure changeWifi(const JsonDocument& change) {
  const std::string ssid = change["ssid"] | std::string();
  if (ssid.empty()) return "The network needs a name";
  if (WIFI_STORE.addCredential(ssid, change["password"] | std::string())) return std::nullopt;
  return "There is no room for another network";
}

Failure deleteWifi(const int index) {
  const auto ssid = index < 0 ? std::nullopt : WIFI_STORE.getSsidAt(static_cast<size_t>(index));
  if (ssid && WIFI_STORE.removeCredential(*ssid)) return std::nullopt;
  return "There is no such network";
}

bool writeCatalogs(Writer& writer) {
  List list(writer);
  JsonDocument entry;
  int index = 0;
  for (const auto& catalog : OPDS_STORE.getServers()) {
    entry.clear();
    entry["index"] = index++;
    entry["name"] = catalog.name;
    entry["url"] = catalog.url;
    entry["username"] = catalog.username;
    entry["hasPassword"] = !catalog.password.empty();
    list.add(entry);
  }
  return list.end();
}

Failure changeCatalogs(const JsonDocument& change) {
  OpdsServer catalog;
  catalog.name = change["name"] | std::string();
  catalog.url = change["url"] | std::string();
  catalog.username = change["username"] | std::string();
  catalog.password = change["password"] | std::string();
  if (catalog.url.empty()) return "The catalog needs an address";
  if (OPDS_STORE.addServer(catalog)) return std::nullopt;
  return "There is no room for another catalog";
}

Failure deleteCatalog(const int index) {
  if (index < 0 || index >= static_cast<int>(OPDS_STORE.getCount())) return "There is no such catalog";
  OPDS_STORE.removeServer(static_cast<size_t>(index));
  return std::nullopt;
}

Failure change(const Document document, const bool remove, const uint8_t* json, const size_t length) {
  JsonDocument body;
  if (deserializeJson(body, reinterpret_cast<const char*>(json), length) || !body.is<JsonObject>()) {
    return "Bad request";
  }
  if (remove) {
    const int index = body["index"] | -1;
    if (document == Document::Wifi) return deleteWifi(index);
    if (document == Document::Catalogs) return deleteCatalog(index);
  } else {
    if (document == Document::Settings) return changeSettings(body);
    if (document == Document::Wifi) return changeWifi(body);
    if (document == Document::Catalogs) return changeCatalogs(body);
  }
  return "Not possible here";
}

bool visit(HalFile& entry, const PsEach each, void* context) {
  char name[500];
  const size_t length = entry.getName(name, sizeof(name));
  const bool folder = entry.isDirectory();
  return each(context, reinterpret_cast<const uint8_t*>(name), length, folder ? 0 : entry.fileSize64(), folder);
}

}  // namespace

extern "C" {

bool ps_tick() {
  resetTaskWatchdogIfSubscribed();
  static uint32_t lastCheck = 0;
  const uint32_t now = millis();
  if (now - lastCheck < 50) return true;
  lastCheck = now;
  return !cancelCheck || !cancelCheck();
}

bool ps_hotspot_address(const PsOut out, void* context) {
  if (!isHotspot()) return false;
  const String address = WiFi.softAPIP().toString();
  return out(context, reinterpret_cast<const uint8_t*>(address.c_str()), address.length());
}

bool ps_read_document(const Document document, const PsOut out, void* context) {
  Writer writer(out, context);
  bool complete = false;
  if (document == Document::Status) complete = writeStatus(writer);
  if (document == Document::Settings) complete = writeSettings(writer);
  if (document == Document::Wifi) complete = writeWifi(writer);
  if (document == Document::Catalogs) complete = writeCatalogs(writer);
  writer.flush();
  return complete;
}

bool ps_change_document(const Document document, const bool remove, const uint8_t* json, const size_t length,
                        const PsOut error, void* context) {
  const Failure failure = change(document, remove, json, length);
  if (failure) error(context, reinterpret_cast<const uint8_t*>(failure->data()), failure->size());
  return !failure;
}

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
  char name[500];
  for (HalFile entry = folder.openNextFile(); entry; entry = folder.openNextFile()) {
    resetTaskWatchdogIfSubscribed();
    entry.getName(name, sizeof(name));
    if (!protectedpaths::isProtectedName(name) && !visit(entry, each, context)) break;
  }
  return true;
}

bool ps_create_folder(const uint8_t* path, const size_t length) { return Storage.mkdir(text(path, length).c_str()); }

bool ps_rename(const uint8_t* from, const size_t fromLength, const uint8_t* to, const size_t toLength) {
  const std::string source = text(from, fromLength);
  const std::string target = text(to, toLength);
  clearBookCache(source);
  if (!ClippingStore::moveBook(source.c_str(), target.c_str())) return false;
  sleepImageChanged(target.c_str());
  return true;
}

bool ps_remove(const uint8_t* path, const size_t length) {
  const std::string name = text(path, length);
  bool isFolder = false;
  {
    HalFile entry = Storage.open(name.c_str());
    isFolder = entry && entry.isDirectory();
    if (isFolder && entry.openNextFile()) return false;
  }
  return isFolder ? Storage.rmdir(name.c_str()) : removeBookFile(name);
}

bool ps_open(const uint8_t* path, const size_t length, const bool create) {
  const std::string name = text(path, length);
  if (create) return Storage.openFileForWrite("WEB", name, file);
  return Storage.openFileForRead("WEB", name, file);
}

int32_t ps_read(uint8_t* buffer, const size_t length) { return file.read(buffer, length); }

bool ps_write(const uint8_t* bytes, const size_t length) {
  resetTaskWatchdogIfSubscribed();
  return file.write(bytes, length) == length;
}

bool ps_close() { return file.close(); }

bool ps_finish_upload(const uint8_t* part, const size_t partLength, const uint8_t* path, const size_t length) {
  const std::string name = text(path, length);
  resetTaskWatchdogIfSubscribed();
  const bool replaced = Storage.replaceFile(text(part, partLength).c_str(), name.c_str());
  // Also after a failure, which may already have removed the old file.
  clearBookCache(name);
  sleepImageChanged(name.c_str());
  if (library::isLibraryBookFile(name)) library::markLibraryIndexDirty();
  return replaced;
}

}  // extern "C"

namespace paperside {

void WebServer::begin(GfxRenderer& renderer) {
  if (server) return;
  {
    RenderLock lock;
    // A transfer can replace a file that a loaded font reads.
    sdFontSystem.releaseForStorage(renderer);
  }
  // Without this the first request after a pause takes seconds.
  WiFi.setSleep(false);
  WiFi.setAutoReconnect(true);
  server = ps_server_start();
  if (server) {
    LOG_INF("WEB", "Server started");
  } else {
    LOG_ERR("WEB", "Port 80 is not free");
  }
}

void WebServer::stop() {
  if (server) ps_server_stop(std::exchange(server, nullptr));
  cancelCheck = nullptr;
}

void WebServer::handleClient() {
  if (server) ps_server_poll(server);
}

void WebServer::setUploadCancelCheck(std::function<bool()> check) { cancelCheck = std::move(check); }

}  // namespace paperside
