#pragma once

namespace paperside {

// Runs the link with phones from src/cargo/link and the server behind it, always in the same task.
class WebServer {
 public:
  WebServer() = default;
  ~WebServer();
  WebServer(const WebServer&) = delete;
  WebServer& operator=(const WebServer&) = delete;

  // Call once a network is there.
  bool begin();
  // Waits a little for a question of a phone, and answers it.
  void handleClient();

 private:
  void* server = nullptr;
};

}  // namespace paperside
