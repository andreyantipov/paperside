#include <WiFi.h>

#include <string>

#include "WifiCredentialStore.h"
#include "paperside/util/RustText.h"

using paperside::text;

// What only the page of the networks needs, for ../../src/device/places.rs.
extern "C" {

using PsNetwork = void (*)(void* context, const uint8_t* name, size_t length, bool isLocked);

bool ps_wifi_seen(const PsNetwork out, void* context) {
  const int16_t count = WiFi.scanComplete();
  if (count == WIFI_SCAN_RUNNING) return false;
  // A scan lists the strongest first.
  for (int16_t i = 0; i < count; ++i) {
    const std::string name = WiFi.SSID(i).c_str();
    out(context, paperside::bytes(name), name.size(), WiFi.encryptionType(i) != WIFI_AUTH_OPEN);
  }
  WiFi.scanDelete();
  return true;
}

void ps_wifi_join(const uint8_t* name, const size_t length, const uint8_t* password, const size_t count) {
  const std::string ssid = text(name, length);
  std::string secret = password ? text(password, count) : std::string();
  if (!password) {
    if (const auto known = WIFI_STORE.findCredential(ssid)) secret = known->password;
  }
  WiFi.disconnect(false);
  // The strongest of several that have this name.
  WiFi.setScanMethod(WIFI_ALL_CHANNEL_SCAN);
  WiFi.setSortMethod(WIFI_CONNECT_AP_BY_SIGNAL);
  WiFi.begin(ssid.c_str(), secret.empty() ? nullptr : secret.c_str());
}

bool ps_wifi_failed() {
  const auto status = WiFi.status();
  return status == WL_CONNECT_FAILED || status == WL_NO_SSID_AVAIL;
}

bool ps_wifi_knows(const uint8_t* name, const size_t length) { return WIFI_STORE.hasSavedCredential(text(name, length)); }

void ps_wifi_keep(const uint8_t* name, const size_t length, const uint8_t* password, const size_t count) {
  const std::string ssid = text(name, length);
  if (count > 0 || !WIFI_STORE.hasSavedCredential(ssid)) WIFI_STORE.addCredential(ssid, text(password, count));
  WIFI_STORE.setLastConnectedSsid(ssid);
}

void ps_wifi_forget(const uint8_t* name, const size_t length) { WIFI_STORE.removeCredential(text(name, length)); }

}  // extern "C"
