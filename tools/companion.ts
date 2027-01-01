/** Takes Picco away from the app and brings it back, as it happens to an iPhone that leaves the house. */
/// <reference lib="dom" />
import assert from "node:assert/strict"
import { createServer, request } from "node:http"
import { gunzipSync, gzipSync } from "node:zlib"
import { Effect, Exit, FileSystem, Scope } from "effect"
import { webkit, type Page } from "playwright-core"
import { booksOn, choose, buildServer, epub, press, runServer, shows, syncs, until } from "./browser.ts"
import { cache } from "./project.ts"
import { testApps } from "./apps.ts"
import { testConnection } from "./connection.ts"
import { testSilence } from "./silence.ts"
import { testUpdate } from "./update.ts"

const port = 8142
const app = `http://localhost:${port}/#/books`

const hides = (page: Page, text: string) =>
  until(`the app no longer shows “${text}”`, async () => !(await page.locator("body").innerText()).includes(text))
const progress = async (page: Page) => Number.parseInt((await page.locator("main > p").last().innerText()) || "0")
const pagesAhead = async (page: Page, count: number) => {
  for (let i = 0; i < count; i++) {
    await page.keyboard.press("ArrowRight")
    await page.waitForTimeout(500)
  }
}

/** Chapter, page, pages, and the characters before the page. */
const placeOf = (bytes: Uint8Array) => {
  const view = new DataView(bytes.buffer, bytes.byteOffset)
  return { chapter: view.getUint16(0, true), offset: view.getUint32(6, true) }
}
const bytesOf = (offset: number) => {
  const view = new DataView(new ArrayBuffer(10))
  view.setUint16(4, 1, true)
  view.setUint32(6, offset, true)
  return new Uint8Array(view.buffer)
}

/** The same server with another version of the app in its page. */
const newApp = Effect.acquireRelease(
  Effect.promise(async () => {
    const server = createServer((question, answer) => {
      const { url = "/", method = "GET", headers } = question
      const isPage = url.split("?")[0] === "/"
      const ask = request({ host: "127.0.0.1", port: port + 1, path: url, method, headers }, async (reply) => {
        const { "content-length": _, ...rest } = reply.headers
        answer.writeHead(reply.statusCode ?? 500, rest)
        if (!isPage) return reply.pipe(answer)
        const page = gunzipSync(Buffer.concat(await reply.toArray())).toString()
        answer.end(gzipSync(page.replace(/app\.js\?v=\w+/, "app.js?v=new")))
      })
      // The version of the page itself is another one too.
      if (isPage) ask.removeHeader("if-none-match")
      // A page that reloads does not wait for its answers.
      ask.on("error", () => answer.destroy())
      question.pipe(ask)
    })
    await new Promise<void>((resolve) => server.listen(port, "127.0.0.1", resolve))
    return server
  }),
  (server) =>
    Effect.promise(async () => {
      server.closeAllConnections()
      await new Promise((resolve) => server.close(resolve))
    })
)

const testMeetings = Effect.gen(function* () {
  const files = yield* FileSystem.FileSystem
  const card = `${cache}/companion/card`
  yield* files.remove(card, { recursive: true, force: true })
  yield* files.makeDirectory(`${card}/.crosspoint`, { recursive: true })
  const chapters = Array.from({ length: 20 }, (_, at) => `Chapter ${at + 1}`)
  const book = epub(chapters, "Read")
  const newBook = epub(chapters, "New")
  const other = epub(chapters, "Never opened")
  yield* files.writeFile(`${card}/Read.epub`, book)
  yield* files.writeFile(`${card}/Never opened.epub`, other)
  yield* files.writeFile(`${card}/Old.epub`, epub(chapters, "Old"))
  // What the first system of Picco leaves on a card, and a book that lies deeper.
  for (const folder of ["fonts", "music", "Classics"]) yield* files.makeDirectory(`${card}/${folder}`)
  yield* files.writeFileString(`${card}/fonts/Serif.ttf`, "font")
  yield* files.writeFileString(`${card}/fonts/License.txt`, "text")
  const deep = epub(chapters, "Deep")
  yield* files.writeFile(`${card}/Classics/Deep.epub`, deep)
  const draft = epub(chapters, "Draft")
  yield* files.writeFile(`${card}/Draft.epub`, draft)
  const progressFile = `${card}/.crosspoint/cache_Read.epub/progress.bin`
  const run = Effect.runPromiseWith(yield* Effect.context<FileSystem.FileSystem>())
  const place = () => run(files.readFile(progressFile)).then(placeOf)

  // Each closes earlier than the test, and also if the test fails.
  const visit = Effect.flatMap(Effect.scope, (scope) => Scope.fork(scope))
  const near = yield* visit
  yield* runServer(card, port).pipe(Scope.provide(near))
  // Only a browser with a folder keeps the files of the app, as the iPhone does.
  const profile = yield* files.makeTempDirectoryScoped()
  const phone = yield* Effect.acquireRelease(
    Effect.tryPromise(() => webkit.launchPersistentContext(profile, { viewport: { width: 402, height: 874 } })),
    (context) => Effect.promise(() => context.close())
  )
  const page = yield* Effect.promise(() => phone.newPage())
  // iOS does not open a page from the Home Screen that `fetch` has saved. This browser is not that strict.
  const wrong: Array<string> = []
  page.on("request", (asked) => {
    if (asked.resourceType() === "fetch" && asked.url().endsWith(`:${port}/`)) wrong.push(asked.url())
  })

  const last = yield* Effect.promise(async () => {
    await page.goto(app)
    await shows(page, "Never opened")
    const more = await page.getByLabel("More about Read").elementHandle()
    // Each book comes to the iPhone by itself, and then has nothing left to come from Picco.
    await syncs(page, "Connected, synced")
    assert.equal(await booksOn(page), 5, "It says that it is synced before every book is there")
    await until("the library shows them", async () => (await page.locator("main svg").count()) > 0)
    assert.ok(await more?.evaluate((button) => button.isConnected), "A finger on a button must not lose it")

    // All books are in one place, and nothing else of the card is.
    await shows(page, "Deep")
    const library = await page.locator("main").innerText()
    assert.ok(!/fonts|music|Classics|License/.test(library), "The library shows folders")
    await press(page, "Deep")
    await until("the deep book opens", async () => /^\d+%$/.test(await page.locator("main > p").last().innerText()))
    const start = await page.frames()[1]!.evaluate(() => {
      const { left } = document.querySelector("h1")!.getBoundingClientRect()
      return left / document.documentElement.getBoundingClientRect().width
    })
    assert.ok(start < 1, "An empty page stands in front of the chapter")
    await page
      .getByLabel("Back")
      .last()
      .evaluate((at: HTMLElement) => at.click())
    await until("it closes into the library", async () => new URL(page.url()).hash === "#/books")
    await page
      .getByLabel("View Options")
      .first()
      .evaluate((at: HTMLElement) => at.click())
    await shows(page, "Collections")
    await press(page, "Collections")
    await shows(page, "Classics")
    assert.ok(!/fonts|music/.test(await page.locator("main").innerText()), "A folder without books is listed")
    await press(page, "Classics")
    await shows(page, "Deep")
    await page.goto(app)
    await shows(page, "Never opened")
    await press(page, "Read")
    await until("the book opens", async () => /^\d+%$/.test(await page.locator("main > p").last().innerText()))
    await pagesAhead(page, 4)
    await until("Picco knows the page", async () => (await place()).offset > 0)
    return place()
  })

  // Picco reads on, and the app follows it.
  const further = last.offset + 20_000
  yield* files.writeFile(progressFile, bytesOf(further))
  const seen = yield* Effect.promise(async () => {
    const before = await progress(page)
    await page.goto(app)
    await press(page, "Read")
    await until("the app opens where Picco stopped", async () => (await progress(page)) > before)
    await page.waitForTimeout(3500)
    // While the pages are laid out, it can be one less for a moment.
    const now = await progress(page)
    assert.deepEqual(await place(), { chapter: 0, offset: further }, "Opening a book is not reading")
    await page.goto(app)
    await shows(page, "Never opened")
    return now
  })

  // Picco is gone.
  yield* Scope.close(near, Exit.void)
  yield* Effect.promise(async () => {
    await page.goto("about:blank")
    await page.goto(app)
    await shows(page, "Never opened")
    await press(page, "Read")
    await until("the book opens without Picco", async () => (await progress(page)) === seen)
    await pagesAhead(page, 3)
    await page.goto(app)
    await shows(page, "Read")
    await page.getByLabel("Books to add").setInputFiles({
      name: "New.epub",
      mimeType: "application/epub+zip",
      buffer: Buffer.from(newBook)
    })
    await shows(page, "New")
    await syncs(page, "Not connected, changes wait", 30)
    await choose(page, "Old", "Delete")
    await shows(page, "from all your devices")
    await page
      .getByRole("alertdialog")
      .getByText("Delete", { exact: true })
      .evaluate((at: HTMLElement) => at.click())
    await hides(page, "Old")
    await choose(page, "Draft", "Rename")
    await page.getByRole("textbox", { name: "Name" }).fill("Final.epub")
    await page.getByLabel("Done").evaluate((at: HTMLElement) => at.click())
    await until("the sheet closes", async () => (await page.getByRole("dialog").count()) === 0)

    // Its settings are here as well, and can be changed.
    await page.goto(`http://localhost:${port}/#/settings`)
    await shows(page, "BOOX Picco")
    await press(page, "Display")
    await shows(page, "Night mode")
    await page.getByRole("switch").evaluate((element: HTMLElement) => element.click())
    await syncs(page, "Not connected, changes wait", 30)
    await page.goto(`http://localhost:${port}/#/settings/wifi`)
    await shows(page, "Home")
    await page.goto(app)
  })
  assert.ok(!(yield* files.exists(`${card}/New.epub`)))

  // It is back, and nobody touches the iPhone.
  const back = yield* visit
  yield* runServer(card, port).pipe(Scope.provide(back))
  yield* Effect.promise(async () => {
    await until("the new book is on Picco", () => run(files.exists(`${card}/New.epub`)))
    await until("Picco knows the page that was read without it", async () => (await place()).offset > further)
    await until("Picco has the changed setting", async () => {
      const settings = await (await fetch(`http://localhost:${port}/api/settings`)).json()
      return settings.some((one: { key: string; value: unknown }) => one.key === "nightMode" && one.value === 1)
    })
    await until("Picco has what was done without it", async () => {
      const names = await run(files.readDirectory(card))
      return names.includes("Final.epub") && !names.includes("Draft.epub") && !names.includes("Old.epub")
    })
    await syncs(page, "Connected, synced")
  })
  assert.ok(Buffer.from(newBook).equals(yield* files.readFile(`${card}/New.epub`)))

  // The light follows the slider, and what the switch on the side sets is locked.
  yield* Effect.promise(async () => {
    await page.goto(`http://localhost:${port}/#/settings/reader/Frontlight`)
    await shows(page, "Set by the side switch")
    assert.ok(await page.getByRole("switch").isDisabled())
    const line = await page.getByRole("slider", { name: "Brightness" }).locator("xpath=../..").boundingBox()
    assert.ok(line)
    await page.mouse.click(line.x + line.width * 0.8, line.y + line.height / 2)
    await until("Picco has the new brightness", async () => {
      const settings = await (await fetch(`http://localhost:${port}/api/settings`)).json()
      return settings.some((one: { key: string; value: number }) => one.key === "brightness" && one.value === 80)
    })
    await page.goto(app)
  })

  // What is deleted on Picco leaves the iPhone too, but a new card gets everything back.
  yield* files.remove(`${card}/Never opened.epub`)
  yield* Effect.promise(async () => {
    await page.getByLabel("Sync").evaluate((at: HTMLElement) => at.click())
    await hides(page, "Never opened")
    await syncs(page, "Connected, synced")
    assert.equal(await booksOn(page), 4)
  })
  yield* files.remove(card, { recursive: true })
  yield* files.makeDirectory(`${card}/.crosspoint`, { recursive: true })
  yield* Effect.promise(async () => {
    await page.getByLabel("Sync").evaluate((at: HTMLElement) => at.click())
    await until("the new card has the books", async () => {
      const names = await run(files.readDirectory(card))
      const isDeepThere = await run(files.exists(`${card}/Classics/Deep.epub`))
      return isDeepThere && ["Read.epub", "New.epub", "Final.epub"].every((name) => names.includes(name))
    })
  })
  for (const [name, bytes] of Object.entries({ Read: book, New: newBook, Final: draft, "Classics/Deep": deep })) {
    assert.ok(Buffer.from(bytes).equals(yield* files.readFile(`${card}/${name}.epub`)), `${name} is damaged`)
  }
  yield* Scope.close(back, Exit.void)

  // It has new firmware, and the iPhone takes the new app from it for good.
  const version = () => page.locator("script[src]").first().getAttribute("src")
  yield* Effect.promise(async () => {
    await page.goto("about:blank")
    await page.goto(app)
    await shows(page, "Read")
    assert.notEqual(await version(), "/app.js?v=new")
  })
  const updated = yield* visit
  yield* runServer(card, port + 1).pipe(Scope.provide(updated))
  yield* newApp.pipe(Scope.provide(updated))
  yield* Effect.promise(() => until("the app is the new one", async () => (await version()) === "/app.js?v=new"))
  yield* Scope.close(updated, Exit.void)
  yield* Effect.promise(async () => {
    await page.goto("about:blank")
    await page.goto(app)
    await shows(page, "Read")
    assert.equal(await version(), "/app.js?v=new")
  })
  assert.deepEqual(wrong, [], "The app fetches its own page")
  yield* Effect.log("Companion: works without Picco, and catches up with it")
}).pipe(Effect.scoped)

export const testCompanion = Effect.andThen(
  buildServer,
  Effect.all([testMeetings, testUpdate, testSilence, testConnection, testApps], { concurrency: 5, discard: true })
)
