/** What the app does by itself whenever Picco is near. */
import { createEffect, createSignal, onSettled } from "solid-js"
import { checkForUpdate, noteVersion } from "@pwa/picco/firmware.ts"
import { picco, PiccoError, run } from "@pwa/picco/picco.ts"
import { away } from "@pwa/picco/presence.ts"
import { renew } from "@pwa/picco/renew.ts"
import { exchangePlace, exchangePlaces } from "./places.ts"
import { reader } from "./settings.ts"
import { library } from "./library.ts"
import { canRead } from "./paths.ts"
import { transfer } from "./uploads.ts"

/** How often it tries again while something waits for Picco. */
const PAUSE = 3000
/** How often it looks otherwise: somebody may read on Picco, or carry it away. */
const REST = 15_000

const SYNCED = "synced"
const [syncedAt, setSyncedAt] = createSignal(Number(localStorage.getItem(SYNCED)) || undefined)
/** Somebody has asked for it. */
const [asked, setAsked] = createSignal(false)
/** Somebody has asked, and Picco did not answer. */
const [unanswered, setUnanswered] = createSignal(false)
let syncNow = async () => {}

/** What there is to say about all of this. */
export const sync = { syncedAt, asked, unanswered, start: () => syncNow() }

export const useCompanion = () => {
  // Any answer of Picco shows that it is back, but only `look` does what waits for that.
  let due = 0
  createEffect(away, (isAway) => {
    if (isAway) due = 0
  })
  onSettled(() => {
    let meeting = false
    let running = Promise.resolve()
    const look = () => {
      if (meeting || document.hidden) return running
      meeting = true
      return (running = meet())
    }
    const meet = async () => {
      void checkForUpdate().catch(() => {})
      try {
        const { book, version } = await run(picco.knock)
        noteVersion(version)
        await renew()
        // First, since a book can take a while.
        if (due === 0 || reader.waiting() > 0) await reader.exchange()
        const isNew = due === 0 || library.pending() > 0
        if (isNew) await library.exchange()
        const sent = await transfer.sendWaiting()
        const exchanged = await exchangePlaces(isNew)
        // The book that is read on Picco right now.
        if (!isNew && canRead(book)) await exchangePlace(book)
        due = sent && exchanged && !away() ? Date.now() + REST : 0
        if (due > 0) {
          localStorage.setItem(SYNCED, String(Date.now()))
          setSyncedAt(Date.now())
        }
        setUnanswered(false)
        if (isNew) await library.bring()
      } catch (error) {
        // It is away, or left in the middle. What is left waits for the next time.
        due = 0
        if (!(error instanceof PiccoError)) reportError(error)
      } finally {
        meeting = false
      }
    }
    const lookAgain = () => {
      due = 0
      void look()
    }
    syncNow = async () => {
      if (asked()) return
      setAsked(true)
      setUnanswered(false)
      // One that is under way can have begun before what is new.
      await running
      due = 0
      await look()
      setUnanswered(away())
      setAsked(false)
    }
    const timer = setInterval(() => void (Date.now() >= due && look()), PAUSE)
    document.addEventListener("visibilitychange", lookAgain)
    library.onTask(() => void (away() || look()))
    void look()
    return () => {
      clearInterval(timer)
      syncNow = async () => {}
      document.removeEventListener("visibilitychange", lookAgain)
    }
  })
}
