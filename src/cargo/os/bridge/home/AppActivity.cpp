#include "AppActivity.h"

#include <Memory.h>

#include <memory>
#include <optional>
#include <utility>

#include "MappedInputManager.h"
#include "activities/ActivityManager.h"
#include "activities/util/KeyboardEntryActivity.h"
#include "paperside/network/Link.h"
#include "paperside/util/RustText.h"

using paperside::text;

namespace {

// The longest line that is written on the keyboard.
constexpr size_t MOST = 500;

struct Question {
  std::string title;
  std::string text;
};
// What the app wants to be written. It asks while it is called, and the keyboard opens after that.
std::optional<Question> asked;

}  // namespace

// The other half of ../../src/device/program.rs.
extern "C" {
void* ps_program_new(const uint8_t* id, size_t length, int32_t action);
void ps_program_free(void* program);
bool ps_program_input(const void* program, uint8_t kind, size_t value);
void ps_program_draw(const void* program, void* host, const PsRect* area);

bool ps_program_typed(const void* program, const uint8_t* text, size_t length);

void ps_open_program(void* host, const uint8_t* id, const size_t length, const int32_t action) {
  static_cast<paperside::Screen&>(*static_cast<paperside::Surface*>(host)).openProgram(text(id, length), action);
}

void ps_ask_text(const uint8_t* title, const size_t length, const uint8_t* value, const size_t count) {
  asked = Question{text(title, length), text(value, count)};
}

void ps_go_home() { activityManager.goHome(); }
}

namespace paperside {

void Screen::openProgram(std::string id, const int action) {
  activityManager.replaceActivity(std::make_unique<AppActivity>(renderer, mappedInput, std::move(id), action));
}

AppActivity::AppActivity(GfxRenderer& renderer, MappedInputManager& mappedInput, std::string id, const int action)
    : Screen("App", renderer, mappedInput), id(std::move(id)), action(action) {}

void AppActivity::onEnter() {
  Activity::onEnter();
  program = ps_program_new(bytes(id), id.size(), action);
  open();
}

void AppActivity::onExit() {
  Activity::onExit();
  closeRouting();
  asked.reset();
  ps_program_free(std::exchange(program, nullptr));
}

void AppActivity::send(const Press press, const size_t value) {
  if (ps_program_input(program, static_cast<uint8_t>(press), value)) requestUpdate();
}

void AppActivity::write() {
  auto question = std::exchange(asked, std::nullopt);
  auto keyboard = makeUniqueNoThrow<KeyboardEntryActivity>(renderer, mappedInput, std::move(question->title),
                                                           std::move(question->text), MOST);
  if (!keyboard) return;
  startActivityForResult(std::move(keyboard), [this](const ActivityResult& result) {
    if (!result.isCancelled) {
      const auto& text = std::get<KeyboardResult>(result.data).text;
      ps_program_typed(program, bytes(text), text.size());
    }
    requestUpdate();
  });
}

void AppActivity::loop() {
  using Button = MappedInputManager::Button;
  if (asked) return write();
  if (const auto line = signs::takeChosen()) return send(Press::Menu, *line);
  const auto meant = gesture();
  if (meant == Meaning::Next) return send(Press::Turn, 1);
  if (meant == Meaning::Previous) return send(Press::Turn, 0);
  if (const auto value = tapped()) return send(wasHeld() ? Press::Hold : Press::Tap, *value);
  if (mappedInput.wasReleased(Button::Confirm)) return send(Press::Confirm);
  if (mappedInput.wasReleased(Button::Back)) return send(Press::Back);
  buttons.onNext([this] { send(Press::Next); });
  buttons.onPrevious([this] { send(Press::Previous); });
  const auto change = link.takeChange();
  // It may be another one by now, or gone.
  if (change == Link::Change::Apps) return activityManager.goHome();
  if (change == Link::Change::Texts) return send(Press::Changed);
  if (isStatusOld()) requestUpdate();
}

void AppActivity::draw(const PsRect& area) { ps_program_draw(program, host(), &area); }

void AppActivity::render(RenderLock&&) {
  if (program) show(HalDisplay::FAST_REFRESH);
}

}  // namespace paperside
