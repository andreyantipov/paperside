#pragma once

#include <cstdint>
#include <string_view>

class GfxRenderer;
class MappedInputManager;

namespace paperside {

// As in the crate `paperside-ui`, where `gesture.rs` says what a movement of the finger means on each of them.
enum class Place : uint8_t { Desktop, App, Sheet, Dock, Controls };
enum class Meaning : uint8_t { Nothing, Home, Dock, Controls, Back, Close, Next, Previous };

// `screen` is the name of the activity.
Place placeOf(std::string_view screen);
// What the finger did in this pass.
Meaning meaningOf(const MappedInputManager& input, const GfxRenderer& renderer, Place place);

}  // namespace paperside
