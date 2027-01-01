/** What the app does by itself whenever Picco is near. */
import { createEffect, createSignal, onSettled } from "solid-js"
import { isInSafari } from "@pwa/install/safari.ts"
import { checkForUpdate, noteVersion } from "@pwa/picco/firmware.ts"
import { picco, PiccoError, run } from "@pwa/picco/picco.ts"
import { away, miss } from "@pwa/picco/presence.ts"
import { renew } from "@pwa/picco/renew.ts"
import { recall } from "@pwa/recall.ts"
import { checkForApps } from "@pwa/picco/registry.ts"
import { apps } from "./apps.ts"
import { exchangePlace, exchangePlaces } from "./places.ts"
import { reader } from "./settings.ts"
import { library } from "./library.ts"
import { canRead } from "./paths.ts"
import { texts } from "./texts.ts"
import { transfer } from "./uploads.ts"

/** How often it tries again while Picco is away. */
const PAUSE = 3000
/** How often it looks otherwise: somebody may read on Picco, or carry it away. The app says so soon after. */
const REST = 6000
/** How often it asks for the texts of apps. Picco has to read all of them for that. */
const TEXTS = 30_000

/** Since they met, everything was exchanged that Picco had time for. */
const [done, setDone] = createSignal(false)
const LAST = "synced"
/** When that was last. */
const [last, setLast] = createSignal(recall(LAST, Number))
/** Somebody has asked for it. */
const [asked, setAsked] = createSignal(false)
let syncNow = async () => true

/** What there is to say about all of this. `start` tells whether Picco has answered. */
export const sync = { done, last, asked, start: () => syncNow() }

/** Tells whether it is done. If Picco only has no time for one thing, the others go on, and this one comes again. */
const unlessRefused = async (work: () => Promise<unknown>) => {
  try {
    await work()
    return true
  } catch (error) {
    if (error instanceof PiccoError && error.status !== 0) return false
    throw error
  }
}

export const useCompanion = () => {
  /** What was exchanged since they met. */
  let had = { clock: false, books: false, settings: false, places: false, files: false, apps: false, texts: 0 }
  const forget = () =>
    void (had = { clock: false, books: false, settings: false, places: false, files: false, apps: false, texts: 0 })
  let due = 0
  // Any answer of Picco shows that it is back, but only `look` does what waits for that.
  createEffect(away, (isAway) => {
    if (!isAway) return
    forget()
    due = 0
    setDone(false)
  })
  onSettled(() => {
    let meeting = false
    let running = Promise.resolve(true)
    const look = () => {
      if (meeting || document.hidden) return running
      meeting = true
      return (running = meet())
    }
    const meet = async () => {
      void checkForUpdate().catch(() => {})
      void checkForApps().catch(() => {})
      let isThere = false
      try {
        const status = await run(picco.knock).catch(async (error: unknown) => {
          // It is there, but speaks as another version of the app does.
          if (error instanceof PiccoError && error.status !== 0) await renew()
          throw error
        })
        isThere = true
        noteVersion(status.version)
        reader.note(status)
        // A newer app can come the next time as well.
        await renew().catch(() => {})
        // Notes and a calendar need it.
        if (!had.clock) had.clock = await unlessRefused(() => run(picco.setClock))
        // The books come first: they are what the app is for. Everything else can wait for them.
        if (!had.books || library.pending() > 0) {
          had.books = await unlessRefused(library.exchange)
          had.files = false
        }
        if (!had.settings || reader.waiting() > 0) had.settings = await unlessRefused(reader.exchange)
        if (!had.apps || apps.waiting() > 0) had.apps = await unlessRefused(apps.exchange)
        if (texts.waiting() > 0 || Date.now() - had.texts > TEXTS) {
          for (const { id, texts: hasTexts } of apps.installed())
            if (hasTexts) await unlessRefused(() => texts.exchange(id))
          had.texts = Date.now()
        }
        await transfer.sendWaiting()
        const wasNew = !had.places
        had.places = await exchangePlaces(wasNew)
        // The book that is read on Picco right now.
        if (!wasNew && canRead(status.book)) await exchangePlace(status.book)
        // Safari only installs the app, which does not get what is stored here.
        if (!had.files && !isInSafari()) had.files = await unlessRefused(library.bring)
        due = Date.now() + REST
        setDone(true)
        setLast(Date.now())
        localStorage.setItem(LAST, `${Date.now()}`)
      } catch (error) {
        // It is away, or left in the middle. What is left waits for the next time.
        due = 0
        if (!(error instanceof PiccoError)) reportError(error)
      } finally {
        meeting = false
      }
      return isThere
    }
    const lookAgain = () => {
      forget()
      due = 0
      void look()
    }
    syncNow = async () => {
      if (asked()) return true
      setAsked(true)
      // One that is under way can have begun before what is new.
      await running
      forget()
      const isThere = await look()
      if (!isThere) miss()
      setAsked(false)
      return isThere
    }
    const timer = setInterval(() => void (Date.now() >= due && look()), PAUSE)
    document.addEventListener("visibilitychange", lookAgain)
    library.onTask(() => void (away() || look()))
    void look()
    return () => {
      clearInterval(timer)
      syncNow = async () => true
      document.removeEventListener("visibilitychange", lookAgain)
    }
  })
}
