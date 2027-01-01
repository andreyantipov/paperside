/** Adds an app to Picco without the internet and Picco at the same time, and writes a note on both. */
import assert from "node:assert/strict"
import { createHash } from "node:crypto"
import { Effect, Exit, FileSystem, Scope } from "effect"
import { webkit, type Page } from "playwright-core"
import { press, runServer, shows, syncs, until } from "./browser.ts"
import { cache } from "./project.ts"

const port = 8154
const app = `http://localhost:${port}/#`
export const GITHUB = "https://raw.githubusercontent.com/**"

/** What the registry says. The server of the tests takes a file like this one for an app. */
export const registryOf = (version: string, file = `notes Notes ${version}`, name = "Paperside") => ({
  file,
  list: JSON.stringify({
    name,
    apps: [
      {
        id: "notes",
        name: "Notes",
        version,
        summary: "Short texts and lists that you write on your iPhone and check on Picco",
        icon: Array.from({ length: 32 }, (_, at) => (at % 4 === 0 ? "#" : ".").repeat(32)),
        file: `notes-${version}.wasm`,
        size: file.length,
        sha256: createHash("sha256").update(file).digest("hex")
      }
    ]
  })
})

const click = (page: Page, label: string) =>
  page
    .getByLabel(label, { exact: true })
    .first()
    .evaluate((element: HTMLElement) => element.click())
const area = (page: Page) => page.getByRole("textbox", { name: "Note" })

export const testApps = Effect.gen(function* () {
  const files = yield* FileSystem.FileSystem
  const card = `${cache}/apps/card`
  const folder = `${card}/.paperside/apps/notes`
  yield* files.remove(card, { recursive: true, force: true })
  yield* files.makeDirectory(card, { recursive: true })
  const run = Effect.runPromiseWith(yield* Effect.context<FileSystem.FileSystem>())
  const notes = async () => {
    const names = (await run(files.readDirectory(folder))).toSorted()
    return Promise.all(names.map((name) => run(files.readFileString(`${folder}/${name}`))))
  }
  const has = async (...texts: ReadonlyArray<string>) => {
    let found = "nothing"
    const look = async () => {
      found = JSON.stringify((await notes()).toSorted())
      return found === JSON.stringify(texts.toSorted())
    }
    await until(`Picco has ${JSON.stringify(texts)}`, look, 45).catch((error: Error) => {
      throw new Error(`${error.message}, but ${found}`, { cause: error })
    })
  }
  const visit = Effect.flatMap(Effect.scope, (scope) => Scope.fork(scope))
  const first = yield* visit
  yield* runServer(card, port).pipe(Scope.provide(first))
  const profile = yield* files.makeTempDirectoryScoped()
  const phone = yield* Effect.acquireRelease(
    Effect.tryPromise(() => webkit.launchPersistentContext(profile, { viewport: { width: 402, height: 874 } })),
    (context) => Effect.promise(() => context.close())
  )
  const page = yield* Effect.promise(() => phone.newPage())
  /** Somebody who presses the button does not wait until the app looks by itself. */
  const hasNow = async (...texts: ReadonlyArray<string>) => {
    await click(page, "Sync")
    await has(...texts)
  }
  let registry = registryOf("0.1.0")
  let served = registry.file
  yield* Effect.promise(async () => {
    await page.route(GITHUB, (route) => {
      const url = route.request().url()
      const headers = { "access-control-allow-origin": "*" }
      if (url.endsWith("/registry.json")) return route.fulfill({ headers, body: registry.list })
      return url.endsWith(".wasm") ? route.fulfill({ headers, body: served }) : route.abort()
    })
    await page.goto(`${app}/apps`)
    await shows(page, "Notes")
    await syncs(page, "Connected, synced")

    // A file that is not the one of the list never gets to Picco.
    served = registry.file.replace("Notes", "Wrong")
    await press(page, "Get")
    await shows(page, "is not what the list of apps promises")
    served = registry.file
  })

  // Picco is away while the iPhone gets the app, and there is no internet when it is back.
  yield* Scope.close(first, Exit.void)
  yield* Effect.promise(async () => {
    await press(page, "Get")
    await shows(page, "Waits for Picco")
    await syncs(page, "Not connected, changes wait", 30)
    await page.unroute(GITHUB)
    await page.route(GITHUB, (route) => route.abort())
  })
  const second = yield* visit
  yield* runServer(card, port).pipe(Scope.provide(second))
  yield* Effect.promise(async () => {
    await until("Picco has the app", () => run(files.exists(`${folder}.wasm`)), 45)
    await until("the app says so", async () => (await page.locator('a[href$="/apps/notes"]').count()) === 1)

    // The return key goes on with the list, and ends it.
    await press(page, "Notes")
    await shows(page, "Nothing Here Yet")
    await click(page, "New Note")
    await until("the note opens", async () => (await area(page).count()) === 1)
    await area(page).focus()
    await page.keyboard.type("Shopping")
    await page.keyboard.press("Enter")
    await click(page, "Checklist")
    await page.keyboard.type("Milk")
    await page.keyboard.press("Enter")
    await page.keyboard.type("Bread")
    assert.equal(await area(page).inputValue(), "Shopping\n○ Milk\n○ Bread")
    await page.keyboard.press("Enter")
    await page.keyboard.press("Enter")
    assert.equal(await area(page).inputValue(), "Shopping\n○ Milk\n○ Bread\n")
    await page.keyboard.press("Backspace")
  })
  yield* Effect.promise(() => has("Shopping\n- [ ] Milk\n- [ ] Bread"))

  // A box is checked on Picco, while another line is written here. Both are kept, in one note.
  const [name = ""] = yield* files.readDirectory(folder)
  yield* files.writeFileString(`${folder}/${name}`, "Shopping\n- [x] Milk\n- [ ] Bread")
  yield* Effect.promise(async () => {
    await area(page).fill("Shopping\n○ Milk\n○ Bread\n○ Tea")
    await hasNow("Shopping\n- [x] Milk\n- [ ] Bread\n- [ ] Tea")
    await until("the page shows both", async () => (await area(page).inputValue()).includes("◉ Milk"))
    assert.ok((await area(page).inputValue()).endsWith("Tea"))

    // A touch on a circle checks its line.
    await area(page).evaluate((element: HTMLTextAreaElement) => {
      element.setSelectionRange("Shopping\n◉ Milk\n".length, "Shopping\n◉ Milk\n".length)
      element.click()
    })
    await hasNow("Shopping\n- [x] Milk\n- [x] Bread\n- [ ] Tea")

    // Picco gets a text, but its answer is lost, and the writing goes on. It stays one note.
    let lost = false
    await page.route("**/api/text?*", async (route) => {
      if (lost || route.request().method() !== "PUT") return route.continue()
      lost = true
      await route.fetch()
      await area(page).fill("Shopping\nEverything")
      await route.abort()
    })
    await area(page).fill("Shopping\nNothing")
    await hasNow("Shopping\nEverything")
    assert.ok(lost)
  })

  // Other words on both: nobody can tell which are right, so there are two notes.
  yield* Effect.promise(() => page.route("**/api/texts?*", (route) => route.fulfill({ status: 503, body: "{}" })))
  yield* files.writeFileString(`${folder}/${name}`, "Words of Picco")
  yield* Effect.promise(async () => {
    await area(page).fill("Words of the iPhone")
    await page.unroute("**/api/texts?*")
    await hasNow("Words of Picco", "Words of the iPhone")
  })

  // What is deleted on one is gone on the other, and a new card gets everything back.
  yield* files.remove(`${folder}/${name}`)
  yield* Effect.promise(async () => {
    await click(page, "Back")
    // The page of a note does not count as a list without the other one.
    await shows(page, "Words of the iPhone")
    await click(page, "Sync")
    await until("the app forgets it", async () => !(await page.locator("main").innerText()).includes("of Picco"), 45)
  })
  yield* files.remove(folder, { recursive: true })
  yield* files.makeDirectory(folder)
  yield* Effect.promise(() => hasNow("Words of the iPhone"))

  // A newer version shows on the tab, and the notes stay. Then the app is removed, and added again.
  yield* Effect.promise(async () => {
    registry = registryOf("0.2.0")
    await page.unroute(GITHUB)
    await page.route(GITHUB, (route) => {
      if (!route.request().url().includes("/andreyantipov/paperside-apps/")) return route.abort()
      const isList = route.request().url().endsWith("/registry.json")
      const headers = { "access-control-allow-origin": "*" }
      return isList || route.request().url().endsWith(".wasm")
        ? route.fulfill({ headers, body: isList ? registry.list : registry.file })
        : route.abort()
    })
    await page.reload()
    await until("the tab shows it", async () => (await page.getByRole("img", { name: "New" }).count()) === 1)
    await press(page, "Update")
    await until(
      "Picco has the new version",
      async () => (await run(files.readFileString(`${folder}.wasm`))).endsWith("0.2.0"),
      20
    )
    await shows(page, "0.2.0")
    await hasNow("Words of the iPhone")
    // The note has one of its own, behind a swipe.
    await page
      .getByText("Delete", { exact: true })
      .last()
      .evaluate((at: HTMLElement) => at.click())
    await page
      .getByRole("alertdialog")
      .getByText("Delete", { exact: true })
      .evaluate((at: HTMLElement) => at.click())
    await until("Picco no longer has it", async () => !(await run(files.exists(`${folder}.wasm`))), 20)
    await press(page, "Get")
    await hasNow("Words of the iPhone")
  })

  // Somebody else has a registry with a newer app of the same name. Picco keeps the one that it has.
  yield* Effect.promise(async () => {
    const other = registryOf("9.0.0", "notes Notes 9.0.0", "Somebody else")
    const extra = other.list.replace(
      '"apps":[',
      `"apps":[${JSON.stringify({ ...JSON.parse(other.list).apps[0], id: "clock", name: "Clock" })},`
    )
    await page.route("**/somebody/apps/registry/**", (route) =>
      route.fulfill({ headers: { "access-control-allow-origin": "*" }, body: extra })
    )
    await page.goto(`${app}/apps/registries`)
    await shows(page, "andreyantipov/paperside-apps")
    const add = async (address: string) => {
      await page.getByRole("textbox", { name: "Name" }).fill(address)
      await page.getByLabel("Done").evaluate((at: HTMLElement) => at.click())
    }
    await click(page, "Add Registry")
    await add("nobody/nothing")
    await shows(page, "Your iPhone needs the internet")
    await add("https://github.com/somebody/apps")
    await shows(page, "Somebody else")
    await page.goto(`${app}/apps`)
    await shows(page, "Clock")
    assert.equal(await page.getByText("9.0.0").count(), 0, "An app is replaced by that of another registry")
    await page.goto(`${app}/apps/registries`)
    await shows(page, "Somebody else")
    await page
      .getByText("Delete", { exact: true })
      .last()
      .evaluate((at: HTMLElement) => at.click())
    await until("the registry is gone", async () => !(await page.locator("main").innerText()).includes("Somebody else"))
    await page.goto(`${app}/apps`)
    await shows(page, "Notes")
    assert.equal(await page.getByText("Clock").count(), 0)
  })
  yield* Effect.log("Apps: added without internet on Picco, and notes are the same on both")
}).pipe(Effect.scoped)
