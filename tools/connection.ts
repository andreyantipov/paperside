/** What a person sees from the first code on: without Picco, when it answers, and when it is gone again. */
/// <reference lib="dom" />
import assert from "node:assert/strict"
import { Effect, Exit, FileSystem, Scope } from "effect"
import { devices, webkit, type BrowserContext, type Page } from "playwright-core"
import { browser, epub, press, runServer, shows, syncs, until } from "./browser.ts"
import { cache } from "./project.ts"

const port = 8152
const app = `http://localhost:${port}/`

const textOf = (page: Page) => page.locator("body").innerText()
/** Tells this test where a page goes. */
declare const goesTo: (url: string) => void
const isOpen = async (page: Page) => (await page.getByRole("dialog").count()) > 0
const spins = async (page: Page) => (await page.getByRole("status").count()) > 0

export const testConnection = Effect.gen(function* () {
  const files = yield* FileSystem.FileSystem
  const card = `${cache}/connection/card`
  yield* files.remove(card, { recursive: true, force: true })
  yield* files.makeDirectory(card, { recursive: true })
  yield* files.writeFile(`${card}/One.epub`, epub(["One"], "One"))
  const visit = Effect.flatMap(Effect.scope, (scope) => Scope.fork(scope))
  const profile = yield* files.makeTempDirectoryScoped()
  const phone = yield* Effect.acquireRelease(
    Effect.tryPromise(() => webkit.launchPersistentContext(profile, devices["iPhone 15"])),
    (context) => Effect.promise(() => context.close())
  )
  // Safari on an iPhone has this, WebKit on a computer does not.
  const standalone = () => void Object.defineProperty(navigator, "standalone", { value: false })
  yield* Effect.promise(() => phone.addInitScript(standalone))
  const opened = yield* browser
  const page = yield* Effect.promise(() => phone.newPage())

  // The second code: Safari shows how to install it, and that Picco is there.
  const first = yield* visit
  yield* runServer(card, port).pipe(Scope.provide(first))
  yield* Effect.promise(async () => {
    await page.goto(app)
    await shows(page, "Install Paperside")
    await syncs(page, "Connected")
    await shows(page, "Download the profile")
    assert.ok(!(await textOf(page)).includes("Open the Share menu"), "The icon would keep the address without HTTPS")
    await press(page, "Continue")
    await shows(page, "Step 2 of 3")
    // The name is the one in the settings of the iPhone, and nothing pretends that it is trusted.
    await press(page, "Continue")
    await shows(page, "is not turned on yet")
    assert.ok(page.url().startsWith("http://"))
  })

  // The certificate is trusted: the app goes on with HTTPS, and only there it is added.
  const trusting = yield* Effect.acquireRelease(
    Effect.tryPromise(() => opened.newContext({ ...devices["iPhone 15"], ignoreHTTPSErrors: true })),
    (context) => Effect.promise(() => context.close())
  )
  yield* Effect.promise(async () => {
    await trusting.addInitScript(standalone)
    const secure = await trusting.newPage()
    await secure.goto(`${app}#/install/trust`)
    await until("the app goes on with HTTPS", async () => secure.url().startsWith("https://"))
    await shows(secure, "Step 3 of 3")
    await shows(secure, "Open the Share menu")
    assert.ok(!(await textOf(secure)).includes("Download the profile"))
    await syncs(secure, "Connected")
  })

  // An icon from before, without HTTPS. iOS opens Safari for `x-safari-https:` only, `x-safari-http:` is an error.
  yield* Effect.promise(async () => {
    const onHomeScreen = () => {
      const ask = globalThis.matchMedia.bind(globalThis)
      globalThis.matchMedia = (query) => (query.includes("standalone") ? ask("all") : ask(query))
      navigation.addEventListener("navigate", ({ destination }) => goesTo(destination.url))
    }
    const toSafari = async (context: BrowserContext, step: string) => {
      const icon = await context.newPage()
      const left: Array<string> = []
      await icon.exposeFunction("goesTo", (url: string) => void (url.startsWith("x-safari") && left.push(url)))
      await icon.addInitScript(onHomeScreen)
      await icon.goto(`${app}#/settings/status`)
      await syncs(icon, "Connected")
      await press(icon, step)
      return { icon, left }
    }
    const old = await toSafari(phone, "Install the certificate")
    await shows(old.icon, "Download the profile")
    await press(old.icon, "Continue")
    await shows(old.icon, "Then tap Continue, and Safari opens")
    await press(old.icon, "Continue")
    await shows(old.icon, "is not turned on yet")
    assert.deepEqual(old.left, [], "Safari has nothing to open without HTTPS")
    await old.icon.close()
    const { icon, left } = await toSafari(trusting, "Continue in Safari")
    await until("Safari opens the installation", async () => left.length > 0)
    assert.match(left[0]!, /^x-safari-https:.*#\/install$/)
    await icon.close()
  })
  yield* Scope.close(first, Exit.void)

  // The iPhone has left the network. Safari has kept the page, and it does not wait for Picco.
  yield* Effect.promise(async () => {
    await page.goto("about:blank")
    await page.goto(app)
    await shows(page, "Download the profile")
    assert.ok(!(await spins(page)), "The installation waits for Picco")
    await syncs(page, "Not connected")
    await page.getByLabel("Sync", { exact: true }).evaluate((at: HTMLElement) => at.click())
    await shows(page, "Open Sync on Picco")
    await press(page, "Try Now")
    await until("it gives up", async () => (await textOf(page)).includes("Try Now"))
    assert.ok(await isOpen(page), "What to do is gone although nothing has changed")
    await press(page, "Scan the Code")
    await shows(page, "Point the Camera at it")
    await press(page, "Back")
  })

  // Sync is on again. Nobody touches the iPhone.
  const second = yield* visit
  yield* runServer(card, port).pipe(Scope.provide(second))
  yield* Effect.promise(async () => {
    await until("it says that they are connected", async () => (await textOf(page)).includes("go back and forth"), 20)
    await until("the sheet closes by itself", async () => !(await isOpen(page)), 20)
    await syncs(page, "Connected")
    await page.goto(`${app}#/books`)
    await syncs(page, "Connected, synced")
  })
  yield* Scope.close(second, Exit.void)

  // Every page says it, and the round button leads to the way back.
  yield* Effect.promise(async () => {
    await syncs(page, "Not connected", 30)
    for (const path of ["settings", "settings/wifi", "settings/update", "settings/status", "collections", "books"]) {
      // The text of the page before must not count.
      await page.goto("about:blank")
      await page.goto(`${app}#/${path}`)
      await syncs(page, "Not connected")
    }
    await page
      .getByLabel("Sync")
      .first()
      .evaluate((at: HTMLElement) => at.click())
    await until("the way back is shown", () => isOpen(page))
  })
  yield* Effect.log("Connection: the app says whether it is there, how to get it back, and takes it by itself")
}).pipe(Effect.scoped)
