#pragma once

#include <Arduino.h>
#include <DNSServer.h>
#include <freertos/FreeRTOS.h>
#include <freertos/semphr.h>
#include <freertos/task.h>

#include <atomic>
#include <mutex>
#include <optional>
#include <string>
#include <string_view>

#include "activities/RenderLock.h"

class GfxRenderer;

namespace paperside {

// Keeps Picco within reach of the iPhone for as long as it is awake, without a screen of its own: it joins a network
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
  // A book is on its way.
  bool isBusy() const { return restartAt != 0 || (lastTransfer != 0 && millis() - lastTransfer < 3000); }

  // How an iPhone finds it. Until the first one has the app, Picco shows this by itself.
  static std::string networkName();
  static const std::string& networkPassword();
  static bool isKnown();
  bool isOpen() const { return open.load(); }
  // Its own network is there only while it is in no other one.
  bool hasOwnNetwork() const { return ownNetwork.load(); }
  bool isPhoneNear() const { return phones.load() > 0; }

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
  std::string reading();
  // Between `hold` and `release`. Returns what is wrong with this firmware, or nothing if Picco will start it.
  const char* install(const std::string& firmware);
  bool isStopping() const { return stopping.load(); }
  void noteTransfer() { lastTransfer = millis(); }

 private:
  struct Place {
    std::string pages, part, file;
    bool put() const;
  };

  void start();
  void run();
  bool startRadio();
  void stopRadio();
  void openOwnNetwork();
  void closeOwnNetwork();

  GfxRenderer& renderer;
  DNSServer names;
  std::optional<RenderLock> drawing;
  TaskHandle_t task = nullptr;
  std::atomic<bool> stopping{false};
  std::atomic<bool> open{false};
  std::atomic<bool> ownNetwork{false};
  std::atomic<uint8_t> phones{0};
  std::atomic<uint32_t> lastTransfer{0};
  std::atomic<bool> finished{false};
  bool paused = false;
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
