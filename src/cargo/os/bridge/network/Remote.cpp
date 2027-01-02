#include <BleKeyBinding.h>
#include <BlePageTurner.h>

#include <optional>
#include <string>
#include <utility>

#include "CrossPointSettings.h"
#include "paperside/util/RustText.h"

using bleturner::Action;
using paperside::text;

namespace {

// In the order of `KEYS` in the crate `settings-app`.
constexpr Action ACTIONS[] = {Action::NextPage,    Action::PrevPage,   Action::NextChapter,
                              Action::PrevChapter, Action::ReaderMenu, Action::Back};
constexpr uint32_t SCAN_MS = 15'000;

// What the switch says, until the radio follows.
std::optional<bool> turning;

void sendPeer(const PsOut out, void* context, const bleturner::Peer& peer) {
  paperside::send(out, context, peer.addr);
  paperside::send(out, context, peer.name[0] != '\0' ? peer.name : peer.addr);
}

bleturner::RemoteTable* ownTable() {
  const auto peer = bleturner::linked();
  return bleturner::editableTable(SETTINGS.ble.remotes, SETTINGS.ble.remoteCount, peer.addr, peer.name);
}

}  // namespace

// The remote that turns pages, for ../../src/device/places.rs.
extern "C" {

struct PsRemoteEvent {
  uint32_t code;
  uint32_t at;
  bool isDown;
  bool isRest;
};

// Called a few times in a second while the page is open, which is when the radio wants its work done.
uint8_t ps_remote_state() {
  if (!SETTINGS.ble.enabled) return 0;
  // One that has just been linked for the first time is the chosen one from now on.
  if (bleturner::service()) SETTINGS.saveToFile();
  const auto now = bleturner::status();
  if (now.running && !now.connected && !now.connecting && !now.scanning) bleturner::scan(SCAN_MS);
  const bool hasFailed = !turning && !now.running && !now.starting && !now.stopping;
  return 1 | (hasFailed ? 2 : 0) | (now.connecting ? 4 : 0);
}

void ps_remote_turn(const bool on) {
  SETTINGS.ble.enabled = on;
  SETTINGS.saveToFile();
  turning = on;
}

// The radio takes a second, and wants memory that is free only while nothing is drawn. So nobody may wait for the page
// meanwhile.
void ps_settle_remote() {
  const auto next = std::exchange(turning, std::nullopt);
  if (!next) return;
  if (*next) {
    bleturner::switchOn();
  } else {
    bleturner::switchOff();
  }
}

void ps_remote_own(const PsOut out, void* context) {
  if (!bleturner::status().running) return;
  for (uint8_t i = 0; i < bleturner::bondCount(); ++i) sendPeer(out, context, bleturner::bond(i));
}

void ps_remote_near(const PsOut out, void* context) {
  if (!bleturner::status().running) return;
  for (uint8_t i = 0; i < bleturner::foundCount(); ++i) sendPeer(out, context, bleturner::found(i));
}

bool ps_remote_linked(const PsOut out, void* context) {
  return bleturner::status().connected && paperside::send(out, context, bleturner::linked().addr);
}

void ps_remote_link(const uint8_t* address, const size_t length, const uint8_t* name, const size_t count) {
  bleturner::scan(0);
  bleturner::pair(text(address, length).c_str(), text(name, count).c_str());
}

void ps_remote_forget(const uint8_t* address, const size_t length) {
  if (bleturner::forget(text(address, length).c_str())) SETTINGS.saveToFile();
}

bool ps_remote_key(const size_t key, const PsOut out, void* context) {
  const auto peer = bleturner::linked();
  const auto* table = bleturner::tableFor(SETTINGS.ble.remotes, SETTINGS.ble.remoteCount, peer.addr, peer.name);
  bleturner::Binding binding;
  if (!table || !bleturner::find(*table, ACTIONS[key], binding)) return false;
  char name[24];
  bleturner::formatCode(name, sizeof(name), binding);
  return paperside::send(out, context, std::string(name) + (binding & bleturner::kHoldBit ? " held" : ""));
}

void ps_remote_clear(const size_t key) {
  if (auto* table = ownTable()) bleturner::clearAction(*table, ACTIONS[key]);
  // Learned before each remote had keys of its own.
  if (ACTIONS[key] == Action::NextPage) SETTINGS.ble.nextKeyUsage = bleturner::kUsageNone;
  if (ACTIONS[key] == Action::PrevPage) SETTINGS.ble.prevKeyUsage = bleturner::kUsageNone;
  SETTINGS.saveToFile();
}

void ps_remote_teach(const size_t key, const uint32_t code, const bool isHeld) {
  auto* table = ownTable();
  if (table && bleturner::learn(*table, ACTIONS[key], code, isHeld)) SETTINGS.saveToFile();
}

bool ps_remote_event(PsRemoteEvent* out) {
  bleturner::Event event;
  if (!bleturner::pollEvent(event)) return false;
  *out = {event.code, event.atMs, event.pressed, event.wasRest};
  return true;
}

}  // extern "C"
