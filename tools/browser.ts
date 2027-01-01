/** The app as an iPhone sees it: the server of the reader on this computer, and a browser. */
/// <reference lib="dom" />
import assert from "node:assert/strict"
import { Effect, Schedule } from "effect"
import { strToU8, zipSync } from "fflate"
import { webkit, type Page } from "playwright-core"
import { cache, run } from "./project.ts"

/** The engine of the iPhone. The flake brings it, for a Mac and for Linux. */
export const browser = Effect.acquireRelease(
  Effect.tryPromise(() => webkit.launch()),
  (opened) => Effect.promise(() => opened.close())
)

const example = ["-p", "paperside-webserver", "--example", "app"]
export const buildServer = run("cargo", ["build", "--quiet", ...example])

/** Runs until its scope ends, and takes a folder for the card. */
export const runServer = Effect.fn("runServer")(function* (card: string, port: number) {
  yield* run(`${cache}/cargo/debug/examples/app`, [card, `${port}`]).pipe(Effect.forkScoped)
  yield* Effect.tryPromise(() => fetch(`http://localhost:${port}/api/status`)).pipe(
    Effect.retry({ schedule: Schedule.spaced("50 millis"), times: 100 })
  )
})

/** The app forbids to run text, which `waitForFunction` does. */
export const until = async (what: string, check: () => Promise<boolean>, seconds = 10) => {
  for (let i = 0; i < seconds * 20; i++) {
    if (await check().catch(() => false)) return
    await new Promise((resolve) => setTimeout(resolve, 50))
  }
  assert.fail(`It never happened: ${what}`)
}
export const shows = async (page: Page, text: string) => {
  let shown = ""
  const look = async () => (shown = await page.locator("body").innerText()).includes(text)
  await until(`the app shows “${text}”`, look).catch((error: Error) => {
    throw new Error(`${error.message}, but “${shown}”`, { cause: error })
  })
}
/** What the button for the connection says to somebody who cannot see its light. */
export const syncs = async (page: Page, state: string, seconds = 10) => {
  let told: string | null = ""
  const look = async () =>
    (told = await page.getByLabel("Sync", { exact: true }).first().getAttribute("aria-description"))!.startsWith(state)
  await until(`the connection is “${state}”`, look, seconds).catch((error: Error) => {
    throw new Error(`${error.message}, but “${told}”`, { cause: error })
  })
}
/** From inside the page: WebKit loses the mouse on a Mac whose screen is off. */
export const press = (page: Page, text: string) =>
  page
    .getByText(text, { exact: true })
    .first()
    .evaluate((element: HTMLElement) => element.click())
/** The smallest book that opens, with these chapters, or one that is as heavy as this. */
export const epub = (chapters: ReadonlyArray<string>, title = "A book", ballast = 0) => {
  const html = (body: string) =>
    `<html xmlns="http://www.w3.org/1999/xhtml"><head><title/></head><body>${body}</body></html>`
  const files = {
    "META-INF/container.xml": `<container xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles>
      <rootfile full-path="book.opf" media-type="application/oebps-package+xml"/></rootfiles></container>`,
    "book.opf": `<package xmlns="http://www.idpf.org/2007/opf" version="3.0">
      <metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:title>${title}</dc:title></metadata><manifest>
      <item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/>
      <item id="text" href="text.xhtml" media-type="application/xhtml+xml"/>
      </manifest><spine><itemref idref="text"/></spine></package>`,
    "nav.xhtml": html(
      `<nav xmlns:epub="http://www.idpf.org/2007/ops" epub:type="toc"><ol>${chapters
        .map((title, at) => `<li><a href="text.xhtml#c${at}">${title}</a></li>`)
        .join("")}</ol></nav>`
    ),
    "text.xhtml": html(
      // Most books ask for a new page where a chapter starts.
      `<div style="page-break-before: always">${chapters
        .map((title, at) => `<h1 id="c${at}">${title}</h1><p>${"A word. ".repeat(400)}</p>`)
        .join("")}</div>`
    )
  }
  // Something that cannot be packed smaller.
  let last = 1
  const heavy = Uint8Array.from({ length: ballast }, () => (last = (last * 48_271) % 2_147_483_647) & 0xff)
  return zipSync({
    ...Object.fromEntries(Object.entries(files).map(([name, text]) => [name, strToU8(text)])),
    ...(ballast > 0 ? { heavy } : {})
  })
}

/** How many books the app keeps in this browser. */
export const booksOn = (page: Page) =>
  page.evaluate(
    () =>
      new Promise<number>((resolve, reject) => {
        const opening = indexedDB.open("paperside")
        opening.addEventListener("error", () => reject(opening.error))
        opening.addEventListener("success", () => {
          const database = opening.result
          const count = database.transaction("books").objectStore("books").count()
          count.addEventListener("success", () => {
            database.close()
            resolve(count.result)
          })
        })
      })
  )

/** Chooses this for a book, and says yes if the app asks. */
export const choose = async (page: Page, book: string, action: string) => {
  await page.getByLabel(`More about ${book}`).evaluate((element: HTMLElement) => element.click())
  await shows(page, action)
  await press(page, action)
}
