/** The app as an iPhone sees it: the server of the reader on this computer, and a browser. */
import { Effect, Schedule } from "effect"
import { strToU8, zipSync } from "fflate"
import { webkit } from "playwright-core"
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

/** The smallest book that opens, with these chapters. */
export const epub = (chapters: ReadonlyArray<string>) => {
  const html = (body: string) =>
    `<html xmlns="http://www.w3.org/1999/xhtml"><head><title/></head><body>${body}</body></html>`
  const files = {
    "META-INF/container.xml": `<container xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles>
      <rootfile full-path="book.opf" media-type="application/oebps-package+xml"/></rootfiles></container>`,
    "book.opf": `<package xmlns="http://www.idpf.org/2007/opf" version="3.0">
      <metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:title>A book</dc:title></metadata><manifest>
      <item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/>
      <item id="text" href="text.xhtml" media-type="application/xhtml+xml"/>
      </manifest><spine><itemref idref="text"/></spine></package>`,
    "nav.xhtml": html(
      `<nav xmlns:epub="http://www.idpf.org/2007/ops" epub:type="toc"><ol>${chapters
        .map((title, at) => `<li><a href="text.xhtml#c${at}">${title}</a></li>`)
        .join("")}</ol></nav>`
    ),
    "text.xhtml": html(
      chapters.map((title, at) => `<h1 id="c${at}">${title}</h1><p>${"A word. ".repeat(400)}</p>`).join("")
    )
  }
  return zipSync(Object.fromEntries(Object.entries(files).map(([name, text]) => [name, strToU8(text)])))
}
