/** Picco is carried away in the middle of a book: no error comes, only silence. */
import { createServer, request, type ServerResponse } from "node:http"
import { Effect, FileSystem } from "effect"
import { webkit } from "playwright-core"
import { booksOn, epub, runServer, shows, until } from "./browser.ts"
import { cache } from "./project.ts"

const port = 8148

/** Passes everything on to the server at the next port, but the first book stops halfway. */
const silent = Effect.acquireRelease(
  Effect.promise(async () => {
    let isFirst = true
    const halfway = (answer: ServerResponse, bytes: Buffer) => void answer.write(bytes.subarray(0, bytes.length / 2))
    const server = createServer((question, answer) => {
      const { url = "/", method = "GET", headers } = question
      const stops = isFirst && method === "GET" && url.startsWith("/api/file?")
      if (stops) isFirst = false
      const ask = request({ host: "127.0.0.1", port: port + 1, path: url, method, headers }, async (reply) => {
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
  })
  yield* Effect.log("Silence: a book that stops halfway comes again")
}).pipe(Effect.scoped)
