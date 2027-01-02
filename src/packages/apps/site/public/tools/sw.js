// Keeps the page on the phone. With internet the newest one is taken, without it the saved one.
const SAVED = "tools"
self.addEventListener("install", (event) =>
  event.waitUntil(
    caches
      .open(SAVED)
      .then((saved) => saved.add("./"))
      .then(() => self.skipWaiting())
  )
)
self.addEventListener("activate", (event) => event.waitUntil(self.clients.claim()))
self.addEventListener("fetch", (event) => {
  if (event.request.mode !== "navigate") return
  const fresh = fetch(event.request, { signal: AbortSignal.timeout(3000) }).then(async (answer) => {
    if (answer.ok) await (await caches.open(SAVED)).put("./", answer.clone())
    return answer
  })
  event.respondWith(fresh.catch(() => caches.match("./")))
})
