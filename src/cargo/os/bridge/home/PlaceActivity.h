#pragma once

#include <string>

#include "network/OtaUpdater.h"
#include "paperside/components/Screen.h"
#include "util/ButtonNavigator.h"

namespace paperside {

// As `Place` in the crate `settings-app`.
enum class Own : uint8_t { Wifi, Remote, Update };

// A page of the settings that has the radio for itself. `Link` rests meanwhile, and begins anew afterwards.
class PlaceActivity final : public Screen {
 public:
  static constexpr char NAME[] = "PapersidePlace";

  PlaceActivity(GfxRenderer& renderer, MappedInputManager& mappedInput, const Own place)
      : Screen(NAME, renderer, mappedInput), place(place) {}

  void onEnter() override;
  void onExit() override;
  void loop() override;
  void render(RenderLock&&) override;
  bool preventAutoSleep() override { return wish != Wish::Nothing; }

  // For the functions that Rust calls. Both take long, so they are done once the screen says so.
  void askNewest() { wish = Wish::Ask; }
  void install() { wish = Wish::Install; }
  void close() { finish(); }
  // 0 is no answer yet, 1 is the newest, 2 a newer one, and 3 trouble.
  uint8_t takeAnswer(std::string& words);

 private:
  enum class Wish : uint8_t { Nothing, Ask, Install };
  enum Answer : uint8_t { NONE, NEWEST, NEWER, TROUBLE };

  void draw(const PsRect& area) override;
  void send(Press press, size_t value = 0);
  void fulfil();
  void answer(Answer kind, std::string words);

  const Own place;
  void* page = nullptr;
  ButtonNavigator buttons;
  uint32_t nextPoll = 0;
  Wish wish = Wish::Nothing;
  OtaUpdater updater;
  Answer answered = NONE;
  std::string words;
};

}  // namespace paperside
