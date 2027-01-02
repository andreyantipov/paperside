#include "Encryption.h"

#include <Logging.h>
#include <Preferences.h>
#include <esp_heap_caps.h>
#include <esp_random.h>
#include <mbedtls/ecp.h>
#include <mbedtls/pk.h>
#include <mbedtls/platform.h>
#include <mbedtls/ssl.h>
#include <mbedtls/x509_crt.h>

#include <algorithm>
#include <cstring>
#include <memory>
#include <mutex>
#include <string>
#include <utility>
#include <vector>

#include "paperside/util/RustText.h"

namespace {

constexpr char STORE[] = "paperside";
constexpr char STORED_KEY[] = "linkKey";
constexpr char STORED_CERTIFICATE[] = "linkCertificate";

using Bytes = std::vector<uint8_t>;

template <typename T, void (*Init)(T*), void (*Free)(T*)>
class Held {
 public:
  Held() { Init(&value); }
  ~Held() { Free(&value); }
  Held(const Held&) = delete;
  Held& operator=(const Held&) = delete;
  T* get() { return &value; }

 private:
  T value;
};
using Key = Held<mbedtls_pk_context, mbedtls_pk_init, mbedtls_pk_free>;
using Certificate = Held<mbedtls_x509_crt, mbedtls_x509_crt_init, mbedtls_x509_crt_free>;
using Draft = Held<mbedtls_x509write_cert, mbedtls_x509write_crt_init, mbedtls_x509write_crt_free>;
using Config = Held<mbedtls_ssl_config, mbedtls_ssl_config_init, mbedtls_ssl_config_free>;
using Tls = Held<mbedtls_ssl_context, mbedtls_ssl_init, mbedtls_ssl_free>;

// The radio is on whenever this is asked, so the numbers are random.
int fillRandom(void*, unsigned char* out, const size_t length) {
  esp_fill_random(out, length);
  return 0;
}

// Each connection has two buffers of 16 KB, which would leave too little of the internal memory to the reader.
void* allocate(const size_t count, const size_t size) {
  constexpr size_t LARGE = 4096;
  if (count * size >= LARGE) {
    if (void* memory = heap_caps_calloc(count, size, MALLOC_CAP_SPIRAM | MALLOC_CAP_8BIT)) return memory;
  }
  return heap_caps_calloc(count, size, MALLOC_CAP_INTERNAL | MALLOC_CAP_8BIT);
}

// Every step of the library returns 0 or a reason.
bool done(const char* step, const int result) {
  if (result != 0) LOG_ERR("TLS", "%s: -0x%04x", step, static_cast<unsigned>(-result));
  return result == 0;
}
#define DONE(call) done(#call, call)

bool makeKey(Key& key) {
  return DONE(mbedtls_pk_setup(key.get(), mbedtls_pk_info_from_type(MBEDTLS_PK_ECKEY))) &&
         DONE(mbedtls_ecp_gen_key(MBEDTLS_ECP_DP_SECP256R1, mbedtls_pk_ec(*key.get()), fillRandom, nullptr));
}

// The code on the screen names this certificate, so a phone trusts no other one. Picco makes it once, and keeps the key to
// itself: in its flash, and not on the card.
class Identity {
 public:
  bool open() {
    mbedtls_platform_set_calloc_free(allocate, heap_caps_free);
    // One that is there but cannot be read now, for want of memory, is read the next time: no phone knows a new one.
    if (!(isKept() ? load() : make())) return false;
    auto* shared = config.get();
    if (!DONE(mbedtls_ssl_config_defaults(shared, MBEDTLS_SSL_IS_SERVER, MBEDTLS_SSL_TRANSPORT_DATAGRAM,
                                          MBEDTLS_SSL_PRESET_DEFAULT)) ||
        !DONE(mbedtls_ssl_conf_own_cert(shared, certificate.get(), key.get()))) {
      return false;
    }
    mbedtls_ssl_conf_rng(shared, fillRandom, nullptr);
    // The phone has asked whether we are here and waits for the answer, so its address is real.
    mbedtls_ssl_conf_dtls_cookies(shared, nullptr, nullptr, nullptr);
    mbedtls_ssl_conf_handshake_timeout(shared, 1000, 8000);
    return true;
  }

  Bytes der;
  Config config;

 private:
  Key key;
  Certificate certificate;

  bool parse(const Bytes& secret) {
    return DONE(mbedtls_pk_parse_key(key.get(), secret.data(), secret.size(), nullptr, 0, fillRandom, nullptr)) &&
           DONE(mbedtls_x509_crt_parse_der(certificate.get(), der.data(), der.size()));
  }

  static bool isKept() {
    Preferences store;
    if (!store.begin(STORE, false)) return true;
    const bool kept = store.isKey(STORED_KEY) && store.isKey(STORED_CERTIFICATE);
    store.end();
    return kept;
  }

  bool load() {
    Preferences store;
    if (!store.begin(STORE, true)) return false;
    Bytes secret(store.getBytesLength(STORED_KEY));
    der.resize(store.getBytesLength(STORED_CERTIFICATE));
    store.getBytes(STORED_KEY, secret.data(), secret.size());
    store.getBytes(STORED_CERTIFICATE, der.data(), der.size());
    store.end();
    return !secret.empty() && !der.empty() && parse(secret);
  }

  bool make() {
    Key made;
    Draft draft;
    uint8_t serial[16];
    esp_fill_random(serial, sizeof(serial));
    serial[0] = (serial[0] & 0x3F) | 0x40;
    mbedtls_x509write_crt_set_version(draft.get(), MBEDTLS_X509_CRT_VERSION_3);
    mbedtls_x509write_crt_set_md_alg(draft.get(), MBEDTLS_MD_SHA256);
    mbedtls_x509write_crt_set_subject_key(draft.get(), made.get());
    mbedtls_x509write_crt_set_issuer_key(draft.get(), made.get());
    // Nobody looks at its name or its dates.
    if (!makeKey(made) || !DONE(mbedtls_x509write_crt_set_serial_raw(draft.get(), serial, sizeof(serial))) ||
        !DONE(mbedtls_x509write_crt_set_subject_name(draft.get(), "CN=Paperside")) ||
        !DONE(mbedtls_x509write_crt_set_issuer_name(draft.get(), "CN=Paperside")) ||
        !DONE(mbedtls_x509write_crt_set_validity(draft.get(), "20250101000000", "20491231235959"))) {
      return false;
    }
    // Both are written from the end of the buffer.
    const auto cut = [](Bytes& buffer, const int length) {
      if (length > 0) buffer.erase(buffer.begin(), buffer.end() - length);
      return length > 0 || done("make", length);
    };
    Bytes secret(256);
    der.resize(1024);
    if (!cut(secret, mbedtls_pk_write_key_der(made.get(), secret.data(), secret.size())) ||
        !cut(der, mbedtls_x509write_crt_der(draft.get(), der.data(), der.size(), fillRandom, nullptr))) {
      return false;
    }
    Preferences store;
    // One that is not kept would be another one tomorrow.
    const bool kept = store.begin(STORE, false) &&
                      store.putBytes(STORED_KEY, secret.data(), secret.size()) == secret.size() &&
                      store.putBytes(STORED_CERTIFICATE, der.data(), der.size()) == der.size();
    store.end();
    if (!kept) LOG_ERR("TLS", "The flash does not keep it");
    return kept && parse(secret);
  }
};

// The link works in its own task, and the screen with the code in another.
std::mutex mutex;
std::shared_ptr<Identity> identity;

std::shared_ptr<Identity> prepared() {
  std::lock_guard<std::mutex> lock(mutex);
  if (!identity) {
    auto next = std::make_shared<Identity>();
    if (next->open()) {
      identity = std::move(next);
    } else {
      LOG_ERR("TLS", "The certificate could not be made");
    }
  }
  return identity;
}

// One phone. The packets come and go through the caller.
struct Tunnel {
  std::shared_ptr<Identity> identity;
  Tls tls;
  const uint8_t* packet = nullptr;
  size_t length = 0;
  PsOut out = nullptr;
  void* context = nullptr;
  uint32_t since = 0, soon = 0, late = 0;
};

int sendPacket(void* self, const unsigned char* bytes, const size_t length) {
  const auto& tunnel = *static_cast<Tunnel*>(self);
  tunnel.out(tunnel.context, bytes, length);
  return static_cast<int>(length);
}

int receivePacket(void* self, unsigned char* bytes, const size_t room) {
  auto& tunnel = *static_cast<Tunnel*>(self);
  if (!tunnel.packet) return MBEDTLS_ERR_SSL_WANT_READ;
  const size_t length = std::min(room, tunnel.length);
  memcpy(bytes, std::exchange(tunnel.packet, nullptr), length);
  return static_cast<int>(length);
}

void setTimer(void* self, const uint32_t soon, const uint32_t late) {
  auto& tunnel = *static_cast<Tunnel*>(self);
  tunnel.since = millis();
  tunnel.soon = soon;
  tunnel.late = late;
}

// What the library expects: nothing is awaited, or how many of the two times have passed.
int readTimer(void* self) {
  const auto& tunnel = *static_cast<Tunnel*>(self);
  if (tunnel.late == 0) return -1;
  const uint32_t passed = millis() - tunnel.since;
  return passed >= tunnel.late ? 2 : passed >= tunnel.soon ? 1 : 0;
}

bool isPause(const int result) { return result == MBEDTLS_ERR_SSL_WANT_READ || result == MBEDTLS_ERR_SSL_WANT_WRITE; }

}  // namespace

// The other half of ../../src/device/link.rs.
extern "C" {

bool ps_certificate(const PsOut out, void* context) {
  const auto shared = prepared();
  return shared && out(context, shared->der.data(), shared->der.size());
}

void ps_random(uint8_t* out, const size_t length) { esp_fill_random(out, length); }

void ps_store_read(const uint8_t* name, const size_t length, const PsOut out, void* context) {
  const std::string key = paperside::text(name, length);
  Preferences store;
  if (!store.begin(STORE, false)) return;
  Bytes kept(store.isKey(key.c_str()) ? store.getBytesLength(key.c_str()) : 0);
  if (!kept.empty()) store.getBytes(key.c_str(), kept.data(), kept.size());
  store.end();
  out(context, kept.data(), kept.size());
}

bool ps_store_write(const uint8_t* name, const size_t length, const uint8_t* bytes, const size_t count) {
  const std::string key = paperside::text(name, length);
  Preferences store;
  if (!store.begin(STORE, false)) return false;
  // The flash does not keep what is empty.
  const bool written = count == 0 ? !store.isKey(key.c_str()) || store.remove(key.c_str())
                                  : store.putBytes(key.c_str(), bytes, count) == count;
  store.end();
  return written;
}

// Null if there is no memory.
void* ps_tunnel_open() {
  auto tunnel = std::make_unique<Tunnel>();
  tunnel->identity = prepared();
  auto* tls = tunnel->tls.get();
  if (!tunnel->identity || !DONE(mbedtls_ssl_setup(tls, tunnel->identity->config.get()))) return nullptr;
  // A full packet of the data channel has 1228 bytes, and the encryption adds its own.
  mbedtls_ssl_set_mtu(tls, 1400);
  mbedtls_ssl_set_bio(tls, tunnel.get(), sendPacket, receivePacket, nullptr);
  mbedtls_ssl_set_timer_cb(tls, tunnel.get(), setTimer, readTimer);
  return tunnel.release();
}

// Without a packet it only looks at the time. `false` means that the phone is gone.
bool ps_tunnel_take(void* self, const uint8_t* packet, const size_t length, const PsOut send, const PsOut hear,
                    void* context) {
  auto& tunnel = *static_cast<Tunnel*>(self);
  auto* tls = tunnel.tls.get();
  tunnel.packet = packet;
  tunnel.length = length;
  tunnel.out = send;
  tunnel.context = context;
  if (!mbedtls_ssl_is_handshake_over(tls)) {
    const int result = mbedtls_ssl_handshake(tls);
    if (result != 0) return isPause(result);
  }
  if (!packet) return true;
  uint8_t buffer[1500];
  for (;;) {
    const int result = mbedtls_ssl_read(tls, buffer, sizeof(buffer));
    if (result <= 0) return isPause(result);
    hear(context, buffer, result);
  }
}

bool ps_tunnel_write(void* self, const uint8_t* bytes, const size_t length, const PsOut send, void* context) {
  auto& tunnel = *static_cast<Tunnel*>(self);
  tunnel.out = send;
  tunnel.context = context;
  return mbedtls_ssl_write(tunnel.tls.get(), bytes, length) == static_cast<int>(length);
}

void ps_tunnel_close(void* self) { delete static_cast<Tunnel*>(self); }

}  // extern "C"

namespace paperside {

void releaseEncryption() {
  std::lock_guard<std::mutex> lock(mutex);
  identity.reset();
}

}  // namespace paperside
