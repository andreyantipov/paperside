// Takes the place of the one that kept a test page here, and leaves nothing behind.
self.addEventListener("install", () => self.skipWaiting())
self.addEventListener("activate", (event) =>
  event.waitUntil(caches.delete("probe").then(() => self.registration.unregister()))
)
