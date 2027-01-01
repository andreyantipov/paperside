/** Picco is carried away in the middle of something: no error comes, only silence. */
import assert from "node:assert/strict"
import { createServer, request, type ServerResponse } from "node:http"
import { Effect, FileSystem } from "effect"
import { webkit } from "playwright-core"
import { booksOn, choose, epub, runServer, shows, until } from "./browser.ts"
import { cache } from "./project.ts"

const port = 8148

/** Passes everything on to the server at the next port, but the first book stops halfway. */
const link = { losesAnswers: false, isAway: false }
const silent = Effect.acquireRelease(
  Effect.promise(async () => {
    let isFirst = true
    const halfway = (answer: ServerResponse, bytes: Buffer) => void answer.write(bytes.subarray(0, bytes.length / 2))
    const server = createServer((question, answer) => {
      const { url = "/", method = "GET", headers } = question
      if (link.isAway) return
      const stops = isFirst && method === "GET" && url.startsWith("/api/file?")
      if (stops) isFirst = false
      const ask = request({ host: "127.0.0.1", port: port + 1, path: url, method, headers }, async (reply) => {
        if (link.losesAnswers && method === "PUT") return void (link.isAway = true)
        answer.writeHead(reply.statusCode ?? 500, reply.headers)
        if (stops) halfway(answer, Buffer.concat(await reply.toArray()))
        else reply.pipe(answer)
      })
      ask.on("error", () => answer.destroy())
      question.pipe(ask)
    })
    await new Promise<void>((resolve) => server.listen(port, "127.0.0.1", resolve))
    return server
  }),
  (server) => Effect.sync(() => server.close().closeAllConnections())
)

export const testSilence = Effect.gen(function* () {
  const files = yield* FileSystem.FileSystem
  const card = `${cache}/silence/card`
  yield* files.remove(card, { recursive: true, force: true })
  yield* files.makeDirectory(card, { recursive: true })
  yield* files.writeFile(`${card}/One.epub`, epub(["One"], "One"))
  yield* files.writeFile(`${card}/Two.epub`, epub(["Two"], "Two"))
  yield* runServer(card, port + 1)
  yield* silent
  const run = Effect.runPromiseWith(yield* Effect.context<FileSystem.FileSystem>())
  // Only a browser with a folder keeps books.
  const profile = yield* files.makeTempDirectoryScoped()
  const phone = yield* Effect.acquireRelease(
    Effect.tryPromise(() => webkit.launchPersistentContext(profile)),
    (context) => Effect.promise(() => context.close())
  )
  const page = yield* Effect.promise(() => phone.newPage())
  yield* Effect.promise(async () => {
    await page.goto(`http://localhost:${port}/#/books`)
    await shows(page, "One")
    await until("the app asks again for the book that stopped", async () => (await booksOn(page)) === 2, 20)

    // A book arrives, but the app does not hear of it. Then it is deleted there, so it must not come back.
    link.losesAnswers = true
    const buffer = Buffer.from(epub(["Three"], "Three"))
    await page
      .getByLabel("Books to add")
      .setInputFiles({ name: "Three.epub", mimeType: "application/epub+zip", buffer })
    const names = () => run(files.readDirectory(card))
    await until("the book arrives", async () => link.isAway && (await names()).includes("Three.epub"))
    await choose(page, "Three", "Delete")
    await shows(page, "from all your devices")
    await page
      .getByRole("alertdialog")
      .getByText("Delete", { exact: true })
      .evaluate((at: HTMLElement) => at.click())
    await until("the upload is given up", async () => (await page.getByLabel("More about Three").count()) === 0)
    Object.assign(link, { losesAnswers: false, isAway: false })
    await until("Picco deletes it too", async () => !(await names()).includes("Three.epub"), 30)
    assert.equal(await booksOn(page), 2)

    // Somebody closes the app at the moment when it has noted that a book is there: nothing after that is saved.
    await page.evaluate(() => {
      const put = IDBObjectStore.prototype.put
      IDBObjectStore.prototype.put = function (value: { waiting?: boolean }) {
        const saved = put.call(this, value)
        if (value.waiting === false) saved.addEventListener("success", () => (Storage.prototype.setItem = () => {}))
        return saved
      }
    })
    const four = Buffer.from(epub(["Four"], "Four"))
    await page
      .getByLabel("Books to add")
      .setInputFiles({ name: "Four.epub", mimeType: "application/epub+zip", buffer: four })
    await shows(page, "Connected · Synced")
    await until("the fourth book arrives", async () => (await names()).includes("Four.epub"))
    await until("the app has heard of it", () =>
      page.evaluate(() => Storage.prototype.setItem.toString() === "() => {}")
    )
    link.isAway = true
    await page.goto("about:blank")
    await page.goto(`http://localhost:${port}/#/books`)
    await shows(page, "Four")
  })
  yield* Effect.log("Silence: a book that stops halfway comes again, and one that is deleted stays away")
}).pipe(Effect.scoped)
