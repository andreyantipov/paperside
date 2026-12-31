#pragma once

namespace paperside {

// HTTPS for WebServer, with certificates that this Picco makes itself. The first connection prepares it.
// Call this once no connection is left, to have the memory back.
void releaseEncryption();

}  // namespace paperside
