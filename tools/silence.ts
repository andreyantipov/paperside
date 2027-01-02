/** Picco is carried away in the middle of something: no error comes, only silence. */
import assert from "node:assert/strict"
import { Effect, FileSystem } from "effect"
import { webkit } from "playwright-core"
import { booksOn, choose, epub, press, runPicco, serveSite, shows, syncs, until } from "./browser.ts"
import { asked, breakLink, type Fault, goWrong, isGone } from "./faults.ts"
import { cache } from "./project.ts"

const port = 8148
const app = `http://localhost:${port}/app/#/books`
/** Belongs to the same site, so that its rules can be changed while the app is closed. */
const closed = `http://localhost:${port}/app/icon.png`
/** As large as the app takes them. */
const PIECE = 256 * 1024

export const testSilence = Effect.gen(function* () {
  const files = yield* FileSystem.FileSystem
  const card = `${cache}/silence/card`
  yield* files.remove(card, { recursive: true, force: true })
  yield* files.makeDirectory(card, { recursive: true })
  yield* files.writeFile(`${card}/One.epub`, epub(["One"], "One"))
  yield* files.writeFile(`${card}/Two.epub`, epub(["Two"], "Two"))
  yield* serveSite(port)
  const address = yield* runPicco(card, port)
  const run = Effect.runPromiseWith(yield* Effect.context<FileSystem.FileSystem>())
  // Only a browser with a folder keeps books.
  const profile = yield* files.makeTempDirectoryScoped()
  const phone = yield* Effect.acquireRelease(
    Effect.tryPromise(() => webkit.launchPersistentContext(profile)),
    (context) => Effect.promise(() => context.close())
  )
  const page = yield* Effect.promise(() => phone.newPage())
  yield* Effect.promise(async () => {
    await breakLink(page)
    await page.goto(closed)
    /** Where the pieces began that were asked for of the large book. */
    const pieces = async () => {
      const all = (await asked(page)).map((one) => new URLSearchParams(one.split("?")[1]))
      const own = all.filter((one) => one.get("path") === "/Large.epub" && one.get("most") === `${PIECE}`)
      return own.map((one) => Number(one.get("from")))
    }
    const isAway: Fault = { ask: "", does: "nothing" }
    // No error comes, only silence.
    await goWrong(page, [{ ask: "^GET /api/file\\?", does: "stops", times: 1 }])
    await page.goto(address)
    await shows(page, "One")
    await until("the app asks again for the book that stopped", async () => (await booksOn(page)) === 2, 20)

    // Picco has no time for its settings. The books come all the same, and what a large one looks like comes first.
    const large = `^GET /api/file\\?path=%2FLarge.epub.*most=${PIECE}`
    await goWrong(page, [
      { ask: "^GET /api/settings", does: "refuses" },
      { ask: `${large}.*from=${2 * PIECE}|${large.replace(`.*most=${PIECE}`, "")}.*from=${2 * PIECE}`, does: "nothing" }
    ])
    await run(files.writeFile(`${card}/Large.epub`, epub(["Large"], "How it is called", 900_000)))
    await page.getByLabel("Sync", { exact: true }).evaluate((at: HTMLElement) => at.click())
    await shows(page, "How it is called")
    await until("two pieces are here", async () => (await pieces()).includes(PIECE))
    assert.equal(await booksOn(page), 2)
    // Somebody closes the app. The next time the book goes on where it was.
    await page.waitForTimeout(500)
    await page.goto(closed)
    await goWrong(page, [isAway])
    await page.goto(app)
    // Without Picco the iPhone still knows how the book looks.
    await shows(page, "How it is called")
    await page.goto(closed)
    await goWrong(page, [])
    await page.goto(app)
    await until("the large book is here", async () => (await booksOn(page)) === 3, 20)
    assert.equal((await pieces())[0], 2 * PIECE, "The book came from its start again")
    await press(page, "How it is called")
    await until("it opens", async () => /^\d+%$/.test(await page.locator("main > p").last().innerText()))
    await run(files.remove(`${card}/Large.epub`))
    await page.goto(closed)
    await page.goto(app)
    await until("it is gone here too", async () => (await booksOn(page)) === 2)

    // A book arrives, but the app does not hear of it. Then it is deleted there, so it must not come back.
    await goWrong(page, [{ ask: "^PUT ", does: "leaves" }])
    const buffer = Buffer.from(epub(["Three"], "Three"))
    await page
      .getByLabel("Books to add")
      .setInputFiles({ name: "Three.epub", mimeType: "application/epub+zip", buffer })
    const names = () => run(files.readDirectory(card))
    await until("the book arrives", async () => (await isGone(page)) && (await names()).includes("Three.epub"))
    await choose(page, "Three", "Delete")
    await shows(page, "from all your devices")
    await page
      .getByRole("alertdialog")
      .getByText("Delete", { exact: true })
      .evaluate((at: HTMLElement) => at.click())
    await until("the upload is given up", async () => (await page.getByLabel("More about Three").count()) === 0)
    await goWrong(page, [])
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
    await syncs(page, "Connected, synced")
    await until("the fourth book arrives", async () => (await names()).includes("Four.epub"))
    await until("the app has heard of it", () =>
      page.evaluate(() => Storage.prototype.setItem.toString() === "() => {}")
    )
    await goWrong(page, [isAway])
    await page.goto(closed)
    await page.goto(app)
    await shows(page, "Four")
  })
  yield* Effect.log("Silence: a book that stops halfway comes again, and one that is deleted stays away")
}).pipe(Effect.scoped)
