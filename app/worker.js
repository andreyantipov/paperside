// Keeps the app on the iPhone. The build puts the names of all its files here, and with them a new version.
const FILES = ["./","assets/index-BSrAUA30.js","assets/index-CIcoQxew.css","icon.png","manifest.webmanifest"]
const VERSION = "c671a92df88b2645"

self.addEventListener("install", (event) =>
  event.waitUntil(
    caches.open(VERSION).then((cache) => cache.addAll(FILES.map((file) => new Request(file, { cache: "reload" }))))
  )
)
self.addEventListener("activate", (event) =>
  event.waitUntil(
    caches
      .keys()
      .then((names) => Promise.all(names.filter((name) => name !== VERSION).map((name) => caches.delete(name))))
  )
)
self.addEventListener("message", () => self.skipWaiting())
self.addEventListener("fetch", (event) => {
  if (new URL(event.request.url).origin !== location.origin) return
  event.respondWith(
    caches
      .open(VERSION)
      .then((cache) => cache.match(event.request, { ignoreSearch: event.request.mode === "navigate" }))
      .then((kept) => kept ?? fetch(event.request))
  )
})
