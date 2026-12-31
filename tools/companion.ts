/** Takes Picco away from the app and brings it back, as it happens to an iPhone that leaves the house. */
/// <reference lib="dom" />
import assert from "node:assert/strict"
import { createServer, request } from "node:http"
import { gunzipSync, gzipSync } from "node:zlib"
import { Effect, Exit, FileSystem, Scope } from "effect"
import { webkit, type Page } from "playwright-core"
import { buildServer, epub, runServer } from "./browser.ts"
import { cache } from "./project.ts"

const port = 8142
const app = `http://localhost:${port}/#/books`

/** The app forbids to run text, which `waitForFunction` does. */
const until = async (what: string, check: () => Promise<boolean>) => {
  for (let i = 0; i < 200; i++) {
    if (await check().catch(() => false)) return
    await new Promise((resolve) => setTimeout(resolve, 50))
  }
  assert.fail(`It never happened: ${what}`)
}
const shows = (page: Page, text: string) =>
  until(`the app shows “${text}”`, async () => (await page.locator("body").innerText()).includes(text))
/** From inside the page: WebKit loses the mouse on a Mac whose screen is off. */
const press = (page: Page, text: string) =>
  page
    .getByText(text, { exact: true })
    .first()
    .evaluate((element: HTMLElement) => element.click())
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

export const testCompanion = Effect.gen(function* () {
  const files = yield* FileSystem.FileSystem
  const card = `${cache}/companion/card`
  yield* files.remove(card, { recursive: true, force: true })
  yield* files.makeDirectory(`${card}/.crosspoint`, { recursive: true })
  const book = epub(Array.from({ length: 20 }, (_, at) => `Chapter ${at + 1}`))
  yield* files.writeFile(`${card}/Read.epub`, book)
  yield* files.writeFile(`${card}/Never opened.epub`, book)
  const progressFile = `${card}/.crosspoint/cache_Read.epub/progress.bin`
  const run = Effect.runPromiseWith(yield* Effect.context<FileSystem.FileSystem>())
  const place = () => run(files.readFile(progressFile)).then(placeOf)

  yield* buildServer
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
    await shows(page, "Never opened.epub")
    await press(page, "Read.epub")
    await until("the book opens", async () => (await page.locator("main > p").last().innerText()) !== "")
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
    await press(page, "Read.epub")
    await until("the app opens where Picco stopped", async () => (await progress(page)) > before)
    const now = await progress(page)
    await page.waitForTimeout(3500)
    assert.deepEqual(await place(), { chapter: 0, offset: further }, "Opening a book is not reading")
    await page.goto(app)
    await shows(page, "Never opened.epub")
    return now
  })

  // Picco is gone.
  yield* Scope.close(near, Exit.void)
  yield* Effect.promise(async () => {
    await page.goto("about:blank")
    await page.goto(app)
    await shows(page, "On This iPhone")
    assert.ok(!(await page.locator("body").innerText()).includes("Never opened.epub"))
    await press(page, "Read.epub")
    await until("the book opens without Picco", async () => (await progress(page)) === seen)
    await pagesAhead(page, 3)
    await page.goto(app)
    await shows(page, "Read.epub")
    await page.getByLabel("Books to add").setInputFiles({
      name: "New.epub",
      mimeType: "application/epub+zip",
      buffer: Buffer.from(book)
    })
    await shows(page, "Not Sent")
  })
  assert.ok(!(yield* files.exists(`${card}/New.epub`)))

  // It is back, and nobody touches the iPhone.
  const back = yield* visit
  yield* runServer(card, port).pipe(Scope.provide(back))
  yield* Effect.promise(async () => {
    await until("the new book is on Picco", () => run(files.exists(`${card}/New.epub`)))
    await until("Picco knows the page that was read without it", async () => (await place()).offset > further)
    await shows(page, "Never opened.epub")
    assert.ok(!(await page.locator("body").innerText()).includes("Not Sent"))
  })
  assert.ok(Buffer.from(book).equals(yield* files.readFile(`${card}/New.epub`)))
  yield* Scope.close(back, Exit.void)

  // It has new firmware, and the iPhone takes the new app from it for good.
  const version = () => page.locator("script[src]").first().getAttribute("src")
  yield* Effect.promise(async () => {
    await page.goto("about:blank")
    await page.goto(app)
    await shows(page, "On This iPhone")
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
    await shows(page, "On This iPhone")
    assert.equal(await version(), "/app.js?v=new")
  })
  assert.deepEqual(wrong, [], "The app fetches its own page")
  yield* Effect.log("Companion: works without Picco, and catches up with it")
}).pipe(Effect.scoped)
