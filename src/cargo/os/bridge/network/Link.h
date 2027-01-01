#pragma once

#include <Arduino.h>
#include <freertos/FreeRTOS.h>
#include <freertos/semphr.h>
#include <freertos/task.h>

#include <atomic>
#include <mutex>
#include <optional>
#include <string>
#include <utility>
#include <string_view>

#include "activities/RenderLock.h"

class GfxRenderer;

namespace paperside {

// Sync: keeps Picco within reach of a phone until somebody turns it off, without a screen of its own. It joins a network
// that it knows or else opens one, and serves the app. All of that runs in one task, so the reader never waits for it.
class Link {
 public:
  explicit Link(GfxRenderer& renderer) : renderer(renderer) {}

  // The main loop calls this in every pass, while it has its turn.
  void update(bool pageShown);
  // Tells by its name whether a screen uses Wi-Fi or the card in its own way. It finds both free.
  static bool isNeededBy(std::string_view screen);
  void beforeScreenChange(bool nextNeedsIt);
  // The last screen has let go of its files. The caller holds the RenderLock.
  void screenClosed();
  // Returns once the radio is off.
  void stop();
  // The switch on the home screen, which stays as it is through sleep.
  bool isOn() const;
  void setOn(bool next);
  // Not while a screen uses the radio in its own way.
  bool isShown() const { return isOn() && !paused; }
  // The app is open on a phone. It asks something every few seconds, so Picco does not fall asleep under it.
  bool isInUse() const { return isBusy() || (lastQuestion != 0 && millis() - lastQuestion < 60'000); }
  // As the app says it: a phone that only is in the network, or was, does not count.
  bool isConnected() const { return lastQuestion != 0 && millis() - lastQuestion < 20'000; }

  // How a phone finds it. Until the first one has the app, Picco shows this by itself.
  static std::string networkName();
  static const std::string& networkPassword();
  static bool isKnown();
  bool isOpen() const { return open.load(); }
  // Its own network is there unless the app is known to come through the one that Picco has joined.
  bool hasOwnNetwork() const { return ownNetwork.load(); }
  // While the codes are shown, its own network is there in any case.
  void invite(const bool shown) { inviting = shown; }

  // The main loop and the server take turns with everything that CrossPoint keeps in memory.
  void beginTurn();
  void endTurn();

  // For the server, in its task.
  enum class Hold : uint8_t { Held, Open, Busy };
  Hold hold(const std::string* path);
  void release();
  bool replacePlace(const std::string& pages, const std::string& part, const std::string& file);
  void settingsChanged() { changedSettings = true; }
  void booksChanged() { refreshHome = true; }
  // What a phone has done to the apps on the card. The screen that shows them takes it in its loop.
  enum class Change : uint8_t { None, Texts, Apps };
  void cardChanged(const Change what) {
    if (change != Change::Apps) change = what;
  }
  Change takeChange() { return std::exchange(change, Change::None); }
  std::string reading();
  // New firmware is on its way, or has stopped.
  void receiving(bool comes);
  // Between `hold` and `release`. Returns what is wrong with this firmware, or nothing if Picco will start it.
  const char* install(const std::string& firmware);
  bool isStopping() const { return stopping.load(); }
  void noteTransfer() { lastTransfer = millis(); }
  // The address of the phone, with its first number in the lowest byte.
  void noteQuestion(uint32_t address);
  // Whether the phone with this address is in the network that Picco has opened.
  bool isInOwnNetwork(uint32_t address) const;

 private:
  // A book is on its way.
  bool isBusy() const { return restartAt != 0 || (lastTransfer != 0 && millis() - lastTransfer < 3000); }

  struct Place {
    std::string pages, part, file;
    bool put() const;
  };

  void start();
  void run();

  GfxRenderer& renderer;
  std::optional<RenderLock> drawing;
  TaskHandle_t task = nullptr;
  // Only the task uses it.
  void* networks = nullptr;
  std::atomic<bool> stopping{false};
  std::atomic<bool> open{false};
  std::atomic<bool> ownNetwork{false};
  std::atomic<bool> inviting{false};
  std::atomic<uint32_t> lastTransfer{0};
  std::atomic<uint32_t> lastQuestion{0};
  std::atomic<bool> finished{false};
  bool paused = false;
  // Read from the flash when it is asked for the first time.
  mutable std::optional<bool> on;
  bool pageWasShown = false;
  bool offered = false;
  uint32_t nextStart = 0;

  std::atomic<int> waiting{0};
  std::mutex readingMutex;
  std::string readingPath;

  // What a change leaves to the main loop. Both sides touch these only in their turn.
  bool reopenBook = false;
  bool refreshHome = false;
  bool changedSettings = false;
  Change change = Change::None;
  // Once Picco starts with its new firmware; 0 if there is none.
  std::atomic<uint32_t> restartAt = 0;
  bool leaving = false;
  bool heldFonts = false;
  bool heldOpenBook = false;
  Place place;
};

extern Link link;

// The turn of the main loop, which gives it up while it waits for the next input.
class Turn {
 public:
  Turn() { link.beginTurn(); }
  ~Turn() { end(); }
  Turn(const Turn&) = delete;
  Turn& operator=(const Turn&) = delete;
  void end() {
    if (mine) link.endTurn();
    mine = false;
  }

 private:
  bool mine = true;
};

}  // namespace paperside
