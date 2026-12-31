#pragma once

namespace paperside {

// Runs the Rust server from src/cargo/webserver, always in the same task.
class WebServer {
 public:
  WebServer() = default;
  ~WebServer();
  WebServer(const WebServer&) = delete;
  WebServer& operator=(const WebServer&) = delete;

  // Call once a network is there.
  bool begin();
  // Answers at most one request, and tells whether there was one.
  bool handleClient();

 private:
  void* server = nullptr;
};

}  // namespace paperside
