#pragma once

#include <functional>

class GfxRenderer;

namespace paperside {

// Runs the Rust server from src/cargo/webserver while the iPhone screen is open. The names match
// CrossPointWebServer, whose place it takes in CrossPointWebServerActivity.
class WebServer {
 public:
  WebServer() = default;
  ~WebServer() { stop(); }
  WebServer(const WebServer&) = delete;
  WebServer& operator=(const WebServer&) = delete;

  // Call once Wi-Fi is connected or the hotspot is up.
  void begin(GfxRenderer& renderer);
  void stop();
  bool isRunning() const { return server != nullptr; }
  // Answers at most one request.
  void handleClient();
  // Asked during long transfers; `true` drops the client.
  void setUploadCancelCheck(std::function<bool()> check);

 private:
  void* server = nullptr;
};

}  // namespace paperside
