#include "PlaceActivity.h"

#include <BlePageTurner.h>
#include <Logging.h>

#include <utility>

#include "CrossPointSettings.h"
#include "MappedInputManager.h"
#include "WifiCredentialStore.h"
#include "paperside/network/Radio.h"
#include "paperside/util/Rest.h"
#include "paperside/util/RustText.h"

using paperside::PlaceActivity;

namespace {

PlaceActivity& placeOf(void* host) { return static_cast<PlaceActivity&>(*static_cast<paperside::Surface*>(host)); }

}  // namespace

// The other half of ../../src/device/places.rs.
extern "C" {
void* ps_place_new(void* host, uint8_t place);
void ps_place_free(void* page);
bool ps_place_input(const void* page, uint8_t kind, size_t value);
bool ps_place_typed(const void* page, const uint8_t* text, size_t length);
bool ps_place_poll(const void* page);
void ps_place_draw(const void* page, void* host, const PsRect* area);
void ps_settle_remote();

void ps_close_place(void* host) { placeOf(host).close(); }

void ps_ask_newest(void* host) { placeOf(host).askNewest(); }

void ps_install_newest(void* host) { placeOf(host).install(); }

uint8_t ps_answer(void* host, const PsOut out, void* context) {
  std::string words;
  const auto kind = placeOf(host).takeAnswer(words);
  paperside::send(out, context, words);
  return kind;
}
}

namespace paperside {

void PlaceActivity::onEnter() {
  Activity::onEnter();
  if (place == Own::Remote) {
    if (SETTINGS.ble.enabled) bleturner::switchOn();
  } else {
    {
      RenderLock lock;
      WIFI_STORE.loadFromFile();
    }
    radio::start("paperside");
  }
  page = ps_place_new(host(), static_cast<uint8_t>(place));
  open();
}

void PlaceActivity::onExit() {
  Activity::onExit();
  closeRouting();
  forgetQuestion();
  ps_place_free(std::exchange(page, nullptr));
  if (place == Own::Remote) {
    ps_settle_remote();
    bleturner::scan(0);
  } else {
    radio::stop();
  }
}

void PlaceActivity::send(const Press press, const size_t value) {
  if (ps_place_input(page, static_cast<uint8_t>(press), value)) requestUpdate();
}

void PlaceActivity::loop() {
  using Button = MappedInputManager::Button;
  if (write([this](const std::string& text) { ps_place_typed(page, bytes(text), text.size()); })) return;
  if (wish != Wish::Nothing) return fulfil();
  if (place == Own::Remote) ps_settle_remote();
  const auto meant = gesture();
  if (meant == Meaning::Next) return send(Press::Turn, 1);
  if (meant == Meaning::Previous) return send(Press::Turn, 0);
  if (const auto value = tapped()) return send(wasHeld() ? Press::Hold : Press::Tap, *value);
  if (mappedInput.wasReleased(Button::Back)) return send(Press::Back);
  if (mappedInput.wasReleased(Button::Confirm)) return send(Press::Confirm);
  buttons.onNext([this] { send(Press::Next); });
  buttons.onPrevious([this] { send(Press::Previous); });
  if (static_cast<int32_t>(millis() - nextPoll) < 0) return;
  // What is found comes one by one, and the screen needs its time for each.
  const bool isNew = ps_place_poll(page);
  nextPoll = millis() + (isNew ? 1000 : 250);
  if (isNew) requestUpdate();
}

void PlaceActivity::answer(const Answer kind, std::string text) {
  words = std::move(text);
  answered = kind;
  nextPoll = millis();
}

uint8_t PlaceActivity::takeAnswer(std::string& text) {
  text = std::exchange(words, {});
  return std::exchange(answered, NONE);
}

void PlaceActivity::fulfil() {
  requestUpdateAndWait();
  if (wish == Wish::Ask) {
    const auto found = updater.checkForUpdate();
    wish = Wish::Nothing;
    if (found == OtaUpdater::NO_UPDATE || (found == OtaUpdater::OK && !updater.isUpdateNewer())) {
      return answer(NEWEST, {});
    }
    if (found == OtaUpdater::OK) return answer(NEWER, updater.getLatestVersion());
    LOG_ERR("UPDATE", "Could not ask for the newest one: %d", found);
    return answer(TROUBLE, "The internet does not answer");
  }
  {
    RenderLock lock;
    rest::beginUpdate(renderer);
    rest::showUpdate(renderer, 0);
  }
  const auto step = [](void* self) {
    auto& own = *static_cast<PlaceActivity*>(self);
    const size_t total = own.updater.getTotalSize();
    if (total == 0) return;
    RenderLock lock;
    rest::showUpdate(own.renderer, static_cast<uint64_t>(own.updater.getProcessedSize()) * 100 / total);
  };
  const auto done = updater.installUpdate(step, this);
  if (done == OtaUpdater::OK) ESP.restart();
  wish = Wish::Nothing;
  LOG_ERR("UPDATE", "Not installed: %d", done);
  answer(TROUBLE, done == OtaUpdater::HTTP_ERROR ? "The internet broke off" : "The update is damaged");
}

void PlaceActivity::draw(const PsRect& area) { ps_place_draw(page, host(), &area); }

void PlaceActivity::render(RenderLock&&) {
  if (page) show(HalDisplay::FAST_REFRESH);
}

}  // namespace paperside
