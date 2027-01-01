#pragma once

#include <cstdint>

// The Wi-Fi of Picco, which ../../src/sync.rs uses through the functions in Radio.cpp.
namespace paperside::radio {

bool start(const char* name);
void stop();
// Whether this address is in the network that Picco has opened.
bool isOwn(uint32_t address);

}  // namespace paperside::radio

extern "C" void ps_radio_close();
