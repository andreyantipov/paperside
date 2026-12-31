/** What the app does by itself whenever Picco is near. */
import { createEffect, onSettled } from "solid-js"
import { picco, run } from "@pwa/picco/picco.ts"
import { away } from "@pwa/picco/presence.ts"
import { renew } from "@pwa/picco/renew.ts"
import { exchangePlaces } from "./places.ts"
import { transfer } from "./uploads.ts"

/** How often it tries again. */
const PAUSE = 3000

export const useCompanion = () => {
  // Any answer of Picco shows that it is back, but only `look` does what waits for that.
  let due = true
  createEffect(away, (isAway) => {
    if (isAway) due = true
  })
  onSettled(() => {
    let meeting = false
    const look = async () => {
      if (meeting || document.hidden) return
      meeting = true
      try {
        await run(picco.knock)
        await renew()
        await transfer.sendWaiting()
        await exchangePlaces()
        due = away()
      } catch {
        // It is away, or left in the middle. What is left waits for the next time.
      } finally {
        meeting = false
      }
    }
    const lookAgain = () => {
      due = true
      void look()
    }
    const timer = setInterval(() => void (due && look()), PAUSE)
    document.addEventListener("visibilitychange", lookAgain)
    void look()
    return () => {
      clearInterval(timer)
      document.removeEventListener("visibilitychange", lookAgain)
    }
  })
}
