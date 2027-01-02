#pragma once

namespace paperside {

// DTLS for the link with a phone, with the one certificate of this Picco. The first use makes it ready.
// Call this once no phone is left, to have the memory back.
void releaseEncryption();

}  // namespace paperside
