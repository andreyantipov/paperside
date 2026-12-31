/**
 * Serves the eink-qemu web page with the firmware built here.
 *
 * The page comes from its public site and is cached, so later runs work offline. One origin for
 * the page and the firmware, plus isolation headers, keeps every browser happy.
 */
import { BunHttpServer } from "@effect/platform-bun"
import { Effect, FileSystem, Layer } from "effect"
import { HttpRouter, HttpServerRequest, HttpServerResponse } from "effect/http"
import { firmware } from "./firmware.ts"
import { cache } from "./project.ts"

const site = "https://serialx.github.io/eink-qemu/"
const pages = `${cache}/emulator`
const port = 8137

const isolation = {
  "Cross-Origin-Opener-Policy": "same-origin",
  "Cross-Origin-Embedder-Policy": "require-corp",
  "Cross-Origin-Resource-Policy": "same-origin",
  "Cache-Control": "no-cache"
}

/** The cached copy of a site file, refreshed when the site has a newer one. */
const fetchPage = Effect.fn("fetchPage")(function*(name: string) {
  const files = yield* FileSystem.FileSystem
  const path = `${pages}/${name}`
  const tag = yield* files.readFileString(`${path}.etag`).pipe(Effect.orElseSucceed(() => ""))
  yield* Effect.tryPromise(async () => {
    const reply = await fetch(site + name, tag === "" ? {} : { headers: { "If-None-Match": tag } })
    if (reply.ok) {
      await Bun.write(path, await reply.arrayBuffer())
      await Bun.write(`${path}.etag`, reply.headers.get("ETag") ?? "")
    }
  }).pipe(Effect.ignore) // Offline: use the cached copy, if there is one.
  return path
})

const page = Effect.gen(function*() {
  const files = yield* FileSystem.FileSystem
  const request = yield* HttpServerRequest.HttpServerRequest
  const name = new URL(request.url, "http://localhost").pathname.slice(1) || "index.html"
  const path = name === "paperside.bin" ? firmware : yield* fetchPage(name)
  if (!(yield* files.exists(path))) return HttpServerResponse.empty({ status: 404 })
  return HttpServerResponse.raw(new Response(Bun.file(path), { headers: isolation }))
}).pipe(Effect.orDie)

export const runEmulator = Effect.gen(function*() {
  yield* Effect.log(`Emulator: http://localhost:${port}/?device=picco&flash=paperside.bin`)
  const routes = HttpRouter.add("GET", "*", page)
  yield* HttpRouter.serve(routes, { disableLogger: true }).pipe(
    Layer.provide(BunHttpServer.layer({ port, hostname: "127.0.0.1" })),
    Layer.launch
  )
})
