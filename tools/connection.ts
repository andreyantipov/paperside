/** What a person sees from the first code on: without Picco, when it answers, and when it is gone again. */
/// <reference lib="dom" />
import assert from "node:assert/strict"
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
    await shows(safari, "Add Paperside to your Home Screen")
    assert.ok(!(await textOf(safari)).includes("Get Paperside"), "The page is about something else")
    assert.equal(safari.url(), `${app}${code}`)
    await safari.goto("about:blank")
    await safari.goto(`${app}${code}`)
    await until("a page that is opened again still knows the code", async () => safari.url() === `${app}${code}`)
    await shows(safari, "Add Paperside to your Home Screen")
    // Without a code it is the page of the project.
    await safari.goto(site)
    await shows(safari, "Get Paperside")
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

  // The code was for one phone only.
  const stranger = yield* Effect.promise(() => opened.newPage())
  yield* Effect.promise(async () => {
    await stranger.goto(address)
    await syncs(stranger, "Not connected")
    await askForIt(stranger)
    await shows(stranger, "Scan the code on Picco")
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
    await until("the way back is shown", () => isOpen(page))
  })
  yield* Effect.log("Connection: one code, and the app says whether Picco is there and takes it back by itself")
}).pipe(Effect.scoped)
