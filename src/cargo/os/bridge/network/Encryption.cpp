#include "Encryption.h"

#include <Logging.h>
#include <Preferences.h>
#include <TrustedTime.h>
#include <esp_heap_caps.h>
#include <esp_random.h>
#include <lwip/sockets.h>
#include <mbedtls/ecp.h>
#include <mbedtls/oid.h>
#include <mbedtls/pk.h>
#include <mbedtls/platform.h>
#include <mbedtls/ssl.h>
#include <mbedtls/ssl_ticket.h>
#include <mbedtls/x509_crt.h>

#include <cerrno>
#include <cstring>
#include <ctime>
#include <memory>
#include <string>
#include <vector>

#include "paperside/util/RustText.h"

namespace {

#define PAPERSIDE_NAME "paperside.local"
constexpr char NAME[] = PAPERSIDE_NAME;
constexpr char ADDRESS[] = "https://" PAPERSIDE_NAME;
static_assert(sizeof(NAME) - 1 == 15, "the lengths in LIMITS belong to this name");

// The authority may sign nothing but certificates for NAME, and none for a number: a phone that trusts it is not
// open to anyone who takes the key out of this Picco. In DER: permitted is the name, excluded is every address.
constexpr uint8_t LIMITS[] = {
    0x30, 0x47,                                                  // NameConstraints
    0xA0, 0x13, 0x30, 0x11, 0x82, 0x0F,                          // permitted, a DNS name
    'p',  'a',  'p',  'e',  'r',  's',  'i', 'd', 'e', '.', 'l', 'o', 'c', 'a', 'l',  //
    0xA1, 0x30, 0x30, 0x0A, 0x87, 0x08,                          // excluded, 0.0.0.0/0
    0,    0,    0,    0,    0,    0,    0,   0,                  //
    0x30, 0x22, 0x87, 0x20,                                      // and ::/0
    0,    0,    0,    0,    0,    0,    0,   0,   0,   0,   0,   0,   0,   0,   0,   0,
    0,    0,    0,    0,    0,    0,    0,   0,   0,   0,   0,   0,   0,   0,   0,   0,
};

constexpr char STORE[] = "paperside";
constexpr char STORED_KEY[] = "authorityKey";
constexpr char STORED_CERTIFICATE[] = "authority";

constexpr time_t DAY = 24 * 60 * 60;
// Used when the clock was never set: 1 January 2027.
constexpr time_t NO_CLOCK = 1798761600;
// iOS refuses a certificate for more than 825 days. This one is made again at each start.
constexpr int VALID_DAYS = 800;
constexpr uint32_t TICKET_SECONDS = 24 * 60 * 60;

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
using Tickets = Held<mbedtls_ssl_ticket_context, mbedtls_ssl_ticket_init, mbedtls_ssl_ticket_free>;
using Tls = Held<mbedtls_ssl_context, mbedtls_ssl_init, mbedtls_ssl_free>;

// Wi-Fi is on whenever this is asked, so the numbers are random.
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

// What both certificates have, and the signature. No bytes mean that it failed.
Bytes sign(Draft& draft, Key& subject, Key& issuer) {
  uint8_t serial[16];
  esp_fill_random(serial, sizeof(serial));
  serial[0] = (serial[0] & 0x3F) | 0x40;
  mbedtls_x509write_crt_set_version(draft.get(), MBEDTLS_X509_CRT_VERSION_3);
  mbedtls_x509write_crt_set_md_alg(draft.get(), MBEDTLS_MD_SHA256);
  mbedtls_x509write_crt_set_subject_key(draft.get(), subject.get());
  mbedtls_x509write_crt_set_issuer_key(draft.get(), issuer.get());
  Bytes der(1024);
  if (!DONE(mbedtls_x509write_crt_set_serial_raw(draft.get(), serial, sizeof(serial))) ||
      !DONE(mbedtls_x509write_crt_set_subject_key_identifier(draft.get())) ||
      !DONE(mbedtls_x509write_crt_set_authority_key_identifier(draft.get()))) {
    return {};
  }
  // It writes from the end of the buffer.
  const int length = mbedtls_x509write_crt_der(draft.get(), der.data(), der.size(), fillRandom, nullptr);
  if (length <= 0) return done("sign", length), Bytes{};
  der.erase(der.begin(), der.end() - length);
  return der;
}

// What the iPhone trusts. Picco makes it once and keeps the key to itself, in its flash and not on the card.
class Authority {
 public:
  // One that is there but cannot be read now, for want of memory, is read the next time: a new one would not be trusted.
  bool open() { return isKept() ? load() : make(); }

  const Bytes& der() const { return encoded; }

  Bytes issue(Key& key) {
    char name[64];
    if (mbedtls_x509_dn_gets(name, sizeof(name), &certificate->get()->subject) <= 0) return {};
    const int64_t trusted = trustedtime::trustedNow();
    const time_t now = trusted > 0 ? static_cast<time_t>(trusted) : NO_CLOCK;
    const auto text = [](const time_t at) {
      char out[16];
      tm parts{};
      gmtime_r(&at, &parts);
      strftime(out, sizeof(out), "%Y%m%d%H%M%S", &parts);
      return std::string(out);
    };
    Draft draft;
    mbedtls_x509_san_list names{};
    names.node.type = MBEDTLS_X509_SAN_DNS_NAME;
    names.node.san.unstructured_name.p = reinterpret_cast<unsigned char*>(const_cast<char*>(NAME));
    names.node.san.unstructured_name.len = strlen(NAME);
    mbedtls_asn1_sequence usage{};
    usage.buf.tag = MBEDTLS_ASN1_OID;
    usage.buf.p = reinterpret_cast<unsigned char*>(const_cast<char*>(MBEDTLS_OID_SERVER_AUTH));
    usage.buf.len = MBEDTLS_OID_SIZE(MBEDTLS_OID_SERVER_AUTH);
    // The clocks of the two may differ a little.
    const bool ready =
        DONE(mbedtls_x509write_crt_set_subject_name(draft.get(), "CN=" PAPERSIDE_NAME)) &&
        DONE(mbedtls_x509write_crt_set_issuer_name(draft.get(), name)) &&
        DONE(mbedtls_x509write_crt_set_validity(draft.get(), text(now - 2 * DAY).c_str(),
                                           text(now + VALID_DAYS * DAY).c_str())) &&
        DONE(mbedtls_x509write_crt_set_basic_constraints(draft.get(), 0, -1)) &&
        DONE(mbedtls_x509write_crt_set_key_usage(draft.get(), MBEDTLS_X509_KU_DIGITAL_SIGNATURE)) &&
        DONE(mbedtls_x509write_crt_set_ext_key_usage(draft.get(), &usage)) &&
        DONE(mbedtls_x509write_crt_set_subject_alternative_name(draft.get(), &names));
    return ready ? sign(draft, key, *ownKey) : Bytes{};
  }

 private:
  std::unique_ptr<Key> ownKey;
  std::unique_ptr<Certificate> certificate;
  Bytes encoded;

  // The library writes the limits, but refuses to read them.
  static int isKnown(void*, const mbedtls_x509_crt*, const mbedtls_x509_buf*, int, const unsigned char*,
                     const unsigned char*) {
    return 0;
  }

  bool parse(const Bytes& key, Bytes der) {
    ownKey = std::make_unique<Key>();
    certificate = std::make_unique<Certificate>();
    encoded = std::move(der);
    return DONE(mbedtls_pk_parse_key(ownKey->get(), key.data(), key.size(), nullptr, 0, fillRandom, nullptr)) &&
           DONE(mbedtls_x509_crt_parse_der_with_ext_cb(certificate->get(), encoded.data(), encoded.size(), 1, isKnown,
                                                       nullptr));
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
    Bytes key(store.getBytesLength(STORED_KEY)), der(store.getBytesLength(STORED_CERTIFICATE));
    store.getBytes(STORED_KEY, key.data(), key.size());
    store.getBytes(STORED_CERTIFICATE, der.data(), der.size());
    store.end();
    return !key.empty() && !der.empty() && parse(key, std::move(der));
  }

  bool make() {
    Key key;
    Draft draft;
    // The number tells two readers apart in the settings of the iPhone.
    char name[32];
    snprintf(name, sizeof(name), "CN=Paperside %04X", static_cast<unsigned>(esp_random() & 0xFFFF));
    const bool ready =
        makeKey(key) && DONE(mbedtls_x509write_crt_set_subject_name(draft.get(), name)) &&
        DONE(mbedtls_x509write_crt_set_issuer_name(draft.get(), name)) &&
        DONE(mbedtls_x509write_crt_set_validity(draft.get(), "20250101000000", "20491231235959")) &&
        DONE(mbedtls_x509write_crt_set_basic_constraints(draft.get(), 1, 0)) &&
        DONE(mbedtls_x509write_crt_set_key_usage(draft.get(), MBEDTLS_X509_KU_KEY_CERT_SIGN)) &&
        DONE(mbedtls_x509write_crt_set_extension(draft.get(), MBEDTLS_OID_NAME_CONSTRAINTS,
                                            MBEDTLS_OID_SIZE(MBEDTLS_OID_NAME_CONSTRAINTS), 1, LIMITS,
                                            sizeof(LIMITS)));
    if (!ready) return false;
    Bytes der = sign(draft, key, key);
    Bytes secret(256);
    const int length = mbedtls_pk_write_key_der(key.get(), secret.data(), secret.size());
    if (der.empty() || length <= 0) return false;
    secret.erase(secret.begin(), secret.end() - length);
    Preferences store;
    // One that is not kept would be another one tomorrow, and the iPhone trusts only this one.
    const bool kept = store.begin(STORE, false) && store.putBytes(STORED_KEY, secret.data(), length) == length &&
                      store.putBytes(STORED_CERTIFICATE, der.data(), der.size()) == der.size();
    store.end();
    if (!kept) LOG_ERR("TLS", "The flash does not keep it");
    return kept && parse(secret, std::move(der));
  }
};

// All connections share it.
class Encryption {
 public:
  bool open() {
    const uint32_t started = millis();
    mbedtls_platform_set_calloc_free(allocate, heap_caps_free);
    if (!authority.open() || !makeKey(key)) return false;
    const Bytes der = authority.issue(key);
    if (der.empty() || !DONE(mbedtls_x509_crt_parse_der(certificate.get(), der.data(), der.size())) ||
        !DONE(mbedtls_ssl_config_defaults(config.get(), MBEDTLS_SSL_IS_SERVER, MBEDTLS_SSL_TRANSPORT_STREAM,
                                    MBEDTLS_SSL_PRESET_DEFAULT)) ||
        !DONE(mbedtls_ssl_conf_own_cert(config.get(), certificate.get(), key.get())) ||
        !DONE(mbedtls_ssl_ticket_setup(tickets.get(), fillRandom, nullptr, MBEDTLS_CIPHER_AES_256_GCM, TICKET_SECONDS))) {
      return false;
    }
    mbedtls_ssl_conf_rng(config.get(), fillRandom, nullptr);
    // With a ticket the next connection skips the slow part.
    mbedtls_ssl_conf_session_tickets_cb(config.get(), mbedtls_ssl_ticket_write, mbedtls_ssl_ticket_parse,
                                        tickets.get());
    LOG_INF("TLS", "Certificate ready in %u ms", static_cast<unsigned>(millis() - started));
    return true;
  }

  Authority authority;
  Config config;

 private:
  Key key;
  Certificate certificate;
  Tickets tickets;
};

std::unique_ptr<Encryption> encryption;

Encryption* prepared() {
  if (!encryption) {
    auto next = std::make_unique<Encryption>();
    if (!next->open()) {
      LOG_ERR("TLS", "The certificate could not be made");
      return nullptr;
    }
    encryption = std::move(next);
  }
  return encryption.get();
}

struct Session {
  int socket;
  Tls tls;
};

int sendBytes(void* context, const unsigned char* bytes, const size_t length) {
  const int sent = lwip_send(static_cast<Session*>(context)->socket, bytes, length, 0);
  if (sent >= 0) return sent;
  return errno == EAGAIN || errno == EWOULDBLOCK || errno == EINTR ? MBEDTLS_ERR_SSL_WANT_WRITE
                                                                   : MBEDTLS_ERR_SSL_INTERNAL_ERROR;
}

int receiveBytes(void* context, unsigned char* bytes, const size_t length) {
  const int received = lwip_recv(static_cast<Session*>(context)->socket, bytes, length, 0);
  if (received >= 0) return received;
  return errno == EAGAIN || errno == EWOULDBLOCK || errno == EINTR ? MBEDTLS_ERR_SSL_WANT_READ
                                                                   : MBEDTLS_ERR_SSL_INTERNAL_ERROR;
}

bool isPause(const int result) { return result == MBEDTLS_ERR_SSL_WANT_READ || result == MBEDTLS_ERR_SSL_WANT_WRITE; }

// As in ../../src/device/encryption.rs.
constexpr int32_t PAUSE = -1, BROKEN = -2;
constexpr int32_t GREETING = 0, SILENT = 1, TALKING = 2;

int32_t resultOf(const int result) {
  if (result >= 0) return result;
  if (result == MBEDTLS_ERR_SSL_PEER_CLOSE_NOTIFY) return 0;
  if (isPause(result)) return PAUSE;
  LOG_INF("TLS", "Connection lost: -0x%04x", static_cast<unsigned>(-result));
  return BROKEN;
}

}  // namespace

extern "C" {

bool ps_secure_address(const PsOut out, void* context) { return paperside::send(out, context, ADDRESS); }

bool ps_certificate(const PsOut out, void* context) {
  auto* shared = prepared();
  return shared && out(context, shared->authority.der().data(), shared->authority.der().size());
}

// The socket still belongs to the caller. Null if there is no memory.
void* ps_session_open(const int socket) {
  auto* shared = prepared();
  if (!shared) return nullptr;
  auto session = std::make_unique<Session>();
  session->socket = socket;
  if (!DONE(mbedtls_ssl_setup(session->tls.get(), shared->config.get()))) return nullptr;
  mbedtls_ssl_set_bio(session->tls.get(), session.get(), sendBytes, receiveBytes, nullptr);
  return session.release();
}

int32_t ps_session_state(void* session) {
  auto* tls = static_cast<Session*>(session)->tls.get();
  if (!mbedtls_ssl_is_handshake_over(tls)) {
    const int result = mbedtls_ssl_handshake(tls);
    if (isPause(result)) return GREETING;
    if (result != 0) return resultOf(result);
  }
  // Reading nothing takes the next record in, if there is one.
  const int result = mbedtls_ssl_read(tls, nullptr, 0);
  if (mbedtls_ssl_get_bytes_avail(tls) > 0) return TALKING;
  return isPause(result) || result == 0 ? SILENT : BROKEN;
}

int32_t ps_session_read(void* session, uint8_t* buffer, const size_t length) {
  return resultOf(mbedtls_ssl_read(static_cast<Session*>(session)->tls.get(), buffer, length));
}

int32_t ps_session_write(void* session, const uint8_t* bytes, const size_t length) {
  return resultOf(mbedtls_ssl_write(static_cast<Session*>(session)->tls.get(), bytes, length));
}

void ps_session_end(void* session) { mbedtls_ssl_close_notify(static_cast<Session*>(session)->tls.get()); }

void ps_session_close(void* session) { delete static_cast<Session*>(session); }

}  // extern "C"

namespace paperside {

void releaseEncryption() { encryption.reset(); }

}  // namespace paperside
