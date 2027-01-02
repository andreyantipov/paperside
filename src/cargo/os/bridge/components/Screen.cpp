#include "Screen.h"

#include <Memory.h>

#include <memory>
#include <utility>

#include "activities/util/KeyboardEntryActivity.h"
#include "paperside/util/RustText.h"

using paperside::text;

namespace {

// The longest line that is written on the keyboard.
constexpr size_t MOST = 500;

struct Question {
  std::string title;
  std::string text;
};
// Rust asks while it is called, and the keyboard opens after that.
std::optional<Question> asked;

}  // namespace

extern "C" void ps_ask_text(const uint8_t* title, const size_t length, const uint8_t* value, const size_t count) {
  asked = Question{text(title, length), text(value, count)};
}

namespace paperside {

void Screen::forgetQuestion() { asked.reset(); }

bool Screen::write(std::function<void(const std::string&)> done) {
  if (!asked) return false;
  auto question = std::exchange(asked, std::nullopt);
  auto keyboard = makeUniqueNoThrow<KeyboardEntryActivity>(renderer, mappedInput, std::move(question->title),
                                                           std::move(question->text), MOST);
  if (!keyboard) return false;
  startActivityForResult(std::move(keyboard), [this, done = std::move(done)](const ActivityResult& result) {
    if (!result.isCancelled) done(std::get<KeyboardResult>(result.data).text);
    requestUpdate();
  });
  return true;
}

}  // namespace paperside
