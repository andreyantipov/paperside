/** The iPhone opens the app from its own copy, with or without the internet. `worker.js` keeps it. */

const HOUR = 3_600_000
/** Nobody has touched anything yet. */
const START = 3000

/** A newer app takes over when somebody opens this one or comes back to it, never under their finger. */
export const keepItself = () => {
  if (import.meta.env.DEV || !("serviceWorker" in navigator)) return
  const started = performance.now()
  let asked = Date.now()
  let isWanted = false
  const begin = async () => {
    const registration = await navigator.serviceWorker.register(`${import.meta.env.BASE_URL}worker.js`)
    const takeOver = () => {
      // A book would close.
      if (!registration.waiting || location.hash.includes("?read")) return
      isWanted = true
      // oxlint-disable-next-line unicorn/require-post-message-target-origin -- this is a worker, not a window
      registration.waiting.postMessage("take over")
    }
    registration.addEventListener("updatefound", () => {
      const next = registration.installing
      next?.addEventListener("statechange", () => void (performance.now() - started < START && takeOver()))
    })
    document.addEventListener("visibilitychange", () => {
      if (document.hidden) return
      takeOver()
      if (Date.now() - asked < HOUR) return
      asked = Date.now()
      // Without the internet there is nothing new.
      registration.update().catch(() => {})
    })
    takeOver()
  }
  navigator.serviceWorker.addEventListener("controllerchange", () => void (isWanted && location.reload()))
  begin().catch(reportError)
}
