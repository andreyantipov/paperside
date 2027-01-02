/** What a person sees from the first code on: without Picco, when it answers, and when it is gone again. */
/// <reference lib="dom" />
import assert from "node:assert/strict"
import { encodeQR } from "qr"
import { Effect, Exit, FileSystem, Scope } from "effect"
import { devices, webkit, type Page } from "playwright-core"
import { browser, epub, press, runPicco, serveSite, shows, syncs, until } from "./browser.ts"
import { cache } from "./project.ts"

const port = 8152
const site = `http://localhost:${port}/`
const app = `${site}app/`

const textOf = (page: Page) => page.locator("body").innerText()
const isOpen = async (page: Page) => (await page.getByRole("dialog").count()) > 0
const askForIt = (page: Page) =>
  page
    .getByLabel("Sync", { exact: true })
    .first()
    .evaluate((at: HTMLElement) => at.click())

type Codes = ReadonlyArray<ReadonlyArray<ReadonlyArray<boolean>>>
/** In the page: a camera that looks at the first of these codes, and at another one once `shown` says so. */
const seesCodes = ({ codes, hasVideo }: { readonly codes: Codes; readonly hasVideo: boolean }) => {
  const canvas = Object.assign(document.createElement("canvas"), { width: 640, height: 640 })
  const paint = canvas.getContext("2d")!
  setInterval(() => {
    const rows = codes[(globalThis as { shown?: number }).shown ?? 0]!
    const side = Math.floor(560 / rows.length)
    paint.fillStyle = "#fff"
    paint.fillRect(0, 0, 640, 640)
    paint.fillStyle = "#000"
    for (const [y, row] of rows.entries())
      for (const [x, isDark] of row.entries()) if (isDark) paint.fillRect(40 + x * side, 40 + y * side, side, side)
  }, 50)
  const getUserMedia = async () => (hasVideo ? canvas.captureStream(20) : new MediaStream())
  Object.defineProperty(navigator, "mediaDevices", { value: { getUserMedia } })
  if (hasVideo) return
  // Then the page takes its pictures from the canvas, as if they had come through the video.
  Object.assign(globalThis, { VideoFrame: undefined })
  const video = { readyState: 4, videoWidth: 640, videoHeight: 640, requestVideoFrameCallback: undefined }
  for (const [name, value] of Object.entries(video)) Object.defineProperty(HTMLVideoElement.prototype, name, { value })
  for (const { prototype } of [CanvasRenderingContext2D, OffscreenCanvasRenderingContext2D]) {
    const draw = prototype.drawImage as (...given: ReadonlyArray<unknown>) => void
    const drawImage = function (this: unknown, from: unknown, ...rest: ReadonlyArray<unknown>) {
      draw.call(this, from instanceof HTMLVideoElement ? canvas : from, ...rest)
    }
    Object.assign(prototype, { drawImage })
  }
}

export const testConnection = Effect.gen(function* () {
  const files = yield* FileSystem.FileSystem
  const card = `${cache}/connection/card`
  yield* files.remove(card, { recursive: true, force: true })
  yield* files.makeDirectory(card, { recursive: true })
  yield* files.writeFile(`${card}/One.epub`, epub(["One"], "One"))
  const visit = Effect.flatMap(Effect.scope, (scope) => Scope.fork(scope))
  const opened = yield* browser
  /** Safari on an iPhone has `standalone`, WebKit on a computer does not. */
  const iPhone = Effect.fn("iPhone")(function* (isStandalone: boolean) {
    const profile = yield* files.makeTempDirectoryScoped()
    const phone = yield* Effect.acquireRelease(
      Effect.tryPromise(() => webkit.launchPersistentContext(profile, devices["iPhone 15"])),
      (context) => Effect.promise(() => context.close())
    )
    return yield* Effect.promise(async () => {
      await phone.addInitScript((value) => void Object.defineProperty(navigator, "standalone", { value }), isStandalone)
      return phone.newPage()
    })
  })
  yield* serveSite(port)
  const first = yield* visit
  const address = yield* runPicco(card, port).pipe(Scope.provide(first))
  const code = new URL(address).hash

  // The Camera opens the code in Safari. What goes on the Home Screen there is the app, with the code in its address.
  const safari = yield* iPhone(false)
  yield* Effect.promise(async () => {
    await safari.goto(`${site}${code}`)
    await shows(safari, "Add to Home Screen")
    assert.equal(safari.url(), `${app}${code}`)
    // Without a code it is the page of the project.
    await safari.goto("about:blank")
    await safari.goto(app)
    await shows(safari, "Firmware for BOOX Picco")
    assert.ok(!(await isOpen(safari)))
    await press(safari, "Install Companion App")
    await shows(safari, "Add to Home Screen")
    assert.ok(await isOpen(safari))
    assert.equal(safari.url(), site, "What goes on the Home Screen from here has the address of its manifest")
  })

  // The icon. Its address is the same each time.
  const page = yield* iPhone(true)
  yield* Effect.promise(async () => {
    await page.goto(address)
    await syncs(page, "Connected, synced")
    assert.ok(!page.url().includes(code), "The code stays in the address")
    await page.goto("about:blank")
    await page.goto(address)
    await syncs(page, "Connected, synced")
  })

  // Added from the page of the project it knows no Picco, and later it may get another one. It reads the code itself.
  yield* Effect.gen(function* () {
    yield* serveSite(port + 1)
    const fresh = yield* runPicco(card, port + 1)
    const other = yield* iPhone(true)
    yield* Effect.promise(async () => {
      const codes = [encodeQR("WIFI:T:WPA;S:Picco;;", "raw"), encodeQR(fresh, "raw")]
      // WebKit on Linux does not play what a canvas gives.
      await other.addInitScript(seesCodes, { codes, hasVideo: process.platform === "darwin" })
      const bare = fresh.split("#")[0]!
      await other.goto(bare)
      // Nobody has to look for it.
      await shows(other, "scan the code that it shows")
      // The icon may still have the code of an older one.
      const old = `${bare}#${"A".repeat(55)}`
      await other.goto("about:blank")
      await other.goto(old)
      await syncs(other, "Not connected", 30)
      await askForIt(other)
      await press(other, "Scan Code")
      await shows(other, "That is another code")
      await other.evaluate(() => void Object.assign(globalThis, { shown: 1 }))
      await syncs(other, "Connected, synced", 30)
      await other.goto("about:blank")
      await other.goto(old)
      await syncs(other, "Connected, synced", 30)
    })
  }).pipe(Effect.scoped)

  // The code was for one phone only.
  const stranger = yield* Effect.promise(() => opened.newPage())
  yield* Effect.promise(async () => {
    await stranger.goto(address)
    await syncs(stranger, "Not connected")
    await askForIt(stranger)
    await shows(stranger, "scan the code that it shows")
    await stranger.close()
  })
  yield* Scope.close(first, Exit.void)

  // The iPhone has left the network.
  yield* Effect.promise(async () => {
    await page.goto("about:blank")
    await page.goto(address)
    await syncs(page, "Not connected", 30)
    await askForIt(page)
    await shows(page, "Open Sync on Picco")
    await press(page, "Try Now")
    await until("it gives up", async () => (await textOf(page)).includes("Try Now"), 20)
    assert.ok(await isOpen(page), "What to do is gone although nothing has changed")
  })

  // Sync is on again. Nobody touches the iPhone.
  const second = yield* visit
  yield* runPicco(card, port).pipe(Scope.provide(second))
  yield* Effect.promise(async () => {
    await until("it says that they are connected", async () => (await textOf(page)).includes("go back and forth"), 30)
    await until("the sheet closes by itself", async () => !(await isOpen(page)), 20)
    await syncs(page, "Connected, synced")
  })
  yield* Scope.close(second, Exit.void)

  // Every page says it, and the round button leads to the way back.
  yield* Effect.promise(async () => {
    await syncs(page, "Not connected", 40)
    for (const path of ["settings", "settings/wifi", "settings/update", "settings/status", "collections", "books"]) {
      await page.goto(`${app}#/${path}`)
      await syncs(page, "Not connected")
    }
    await askForIt(page)
    // It tries for ten seconds first.
    await until("the way back is shown", () => isOpen(page), 20)
  })
  yield* Effect.log("Connection: one code, and the app says whether Picco is there and takes it back by itself")
}).pipe(Effect.scoped)
