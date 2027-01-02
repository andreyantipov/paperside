#include "Radio.h"

#include <DNSServer.h>
#include <ESPmDNS.h>
#include <HalPowerManager.h>
#include <Logging.h>
#include <Preferences.h>
#include <WiFi.h>
#include <esp_netif.h>

#include <string>

#include "Link.h"
#include "WifiCredentialStore.h"
#include "paperside/util/RustText.h"

using paperside::Link;
using paperside::text;

namespace {

constexpr int CHANNEL = 6;
constexpr char STORE[] = "paperside";
constexpr char MEETING_PLACE[] = "meetingPlace";

DNSServer names;

}  // namespace

// Of ../../src/device/link.rs.
extern "C" bool ps_link_name(PsOut out, void* context);

// The other half of ../../src/device/networks.rs.
extern "C" {

uint32_t ps_now() { return millis(); }

bool ps_radio_joined(const PsOut out, void* context) {
  return WiFi.status() == WL_CONNECTED && paperside::send(out, context, WiFi.SSID().c_str());
}

size_t ps_radio_known() { return WIFI_STORE.getCredentialCount(); }

bool ps_radio_look() {
  WiFi.scanDelete();
  const bool looks = WiFi.scanNetworks(true) != WIFI_SCAN_FAILED;
  if (!looks) LOG_ERR("LINK", "Cannot look around");
  return looks;
}

bool ps_radio_found(const PsOut out, void* context) {
  const int16_t count = WiFi.scanComplete();
  if (count == WIFI_SCAN_RUNNING) return false;
  LOG_INF("LINK", "Found %d networks", count);
  // A scan lists the strongest first.
  for (int16_t i = 0; i < count; ++i) {
    const std::string name = WiFi.SSID(i).c_str();
    if (WIFI_STORE.hasSavedCredential(name)) paperside::send(out, context, name);
  }
  WiFi.scanDelete();
  return true;
}

void ps_radio_join(const uint8_t* name, const size_t length) {
  const auto known = WIFI_STORE.findCredential(text(name, length));
  if (known) WiFi.begin(known->ssid.c_str(), known->password.empty() ? nullptr : known->password.c_str());
}

void ps_radio_give_up() { WiFi.disconnect(false); }

void ps_radio_note_joined(const uint8_t* name, const size_t length) {
  LOG_INF("LINK", "Joined %s: %s", text(name, length).c_str(), WiFi.localIP().toString().c_str());
  // The other screens of CrossPoint offer this one first.
  WIFI_STORE.setLastConnectedSsid(text(name, length));
}

bool ps_radio_open() {
  const std::string name = Link::networkName();
  if (!WiFi.softAP(name.c_str(), Link::networkPassword().c_str(), CHANNEL, 0, 4, false, WIFI_AUTH_WPA2_PSK)) {
    LOG_ERR("LINK", "The network did not open");
    return false;
  }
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
  LOG_INF("LINK", "Open as %s: %s", name.c_str(), WiFi.softAPIP().toString().c_str());
  return true;
}

void ps_radio_close() {
  names.stop();
  WiFi.softAPdisconnect(true);
  // The radio may rest between two beacons of the network that Picco is in.
  WiFi.setSleep(true);
  LOG_INF("LINK", "Closed its own network");
}

size_t ps_radio_phones() { return WiFi.softAPgetStationNum(); }

void ps_meeting_place(const PsOut out, void* context) {
  Preferences store;
  store.begin(STORE, false);
  paperside::send(out, context, store.getString(MEETING_PLACE, "").c_str());
  store.end();
}

void ps_set_meeting_place(const uint8_t* name, const size_t length) {
  Preferences store;
  store.begin(STORE, false);
  store.putString(MEETING_PLACE, text(name, length).c_str());
  store.end();
}

}  // extern "C"

namespace paperside::radio {

bool start() {
  // The radio does not start well at the low speed of an idle reader.
  HalPowerManager::Lock fullSpeed;
  WiFi.persistent(false);
  WiFi.setAutoReconnect(false);
  if (!WiFi.mode(WIFI_STA)) {
    LOG_ERR("LINK", "The radio did not start");
    return false;
  }
  const auto announce = [](void*, const uint8_t* name, const size_t length) {
    return MDNS.begin(text(name, length).c_str());
  };
  if (!ps_link_name(announce, nullptr)) LOG_ERR("LINK", "The name was not announced");
  return true;
}

void stop() {
  MDNS.end();
  WiFi.scanDelete();
  WiFi.disconnect(false);
  WiFi.mode(WIFI_OFF);
}

bool isOwn(const uint32_t address) {
  // The first three numbers are the network.
  constexpr uint32_t NETWORK = 0x00FFFFFF;
  return ((address ^ static_cast<uint32_t>(WiFi.softAPIP())) & NETWORK) == 0;
}

}  // namespace paperside::radio
