/**
 * Runs the built firmware in QEMU and shows its screen in the browser.
 *
 * The app at `/app` works with this Picco as with a real one: the books it lists are on the card.
 */
import { createServer } from "node:http"
import { NodeHttpServer } from "@effect/platform-node"
import { Effect, FileSystem, Layer } from "effect"
import { HttpRouter, HttpServerRequest, HttpServerResponse } from "effect/http"
import { buildSite } from "./app.ts"
import { serveSite } from "./browser.ts"
import { card, makeCard } from "./card.ts"
import { buildFirmware, firmware } from "./firmware.ts"
import { makeFlash } from "./flash.ts"
import { cache, pwa, read, root, run } from "./project.ts"

const out = `${cache}/emulator`
const port = 8137
/**
 * The page of the app and the link of Picco have the same one. A second one for the link would not work: QEMU answers
 * from either of them, and a browser expects the answer where it has asked.
 */
const link = 8138

const qemu = (command: string, ...steps: ReadonlyArray<string>) =>
  read("eink-qemu", [command, "--session", out, ...steps])

const startPicco = Effect.gen(function* () {
  const files = yield* FileSystem.FileSystem
  if (!(yield* files.exists(`${firmware}/firmware.bin`))) yield* buildFirmware
  yield* makeCard
  // One that was left behind still holds the port and the card.
  yield* qemu("stop").pipe(Effect.ignore)
  yield* files.remove(out, { recursive: true, force: true })
  yield* read("eink-qemu", [
    "start",
    yield* makeFlash(firmware),
    "--machine",
    "picco",
    "--out",
    out,
    "--hold-timeout",
    "604800",
    "--sd",
    card,
    "--sd-in-place",
    "--wifi",
    "--turbo",
    "--sleep",
    "off",
    "--input-quiet",
    "0",
    "wait-log:Joined",
    `hmp:hostfwd_add udp:127.0.0.1:${link}-:41234`
  ])
})

const picco = Effect.acquireRelease(startPicco, () => qemu("stop").pipe(Effect.ignore))

const steps = /^(touch:\d+,\d+(:\d+)?|swipe:\d+,\d+,\d+,\d+|press:(up|down|power)(:\d+)?|reset)$/

const page = Effect.gen(function* () {
  const files = yield* FileSystem.FileSystem
  const request = yield* HttpServerRequest.HttpServerRequest
  const { pathname } = new URL(request.url, "http://localhost")
  if (request.method === "POST") {
    const step = yield* request.text
    const ours = request.headers.origin === `http://${request.headers.host}`
    if (!ours || !steps.test(step)) return HttpServerResponse.empty({ status: 400 })
    yield* qemu("do", step)
    return HttpServerResponse.empty()
  }
  // What the code on its screen says. Only a build for a computer writes it down.
  const code = (yield* files.readFileString(`${out}/log.txt`)).match(/#[\w-]{55}/g)?.at(-1) ?? ""
  if (pathname === "/app") return HttpServerResponse.redirect(`http://localhost:${link}/app/${code}`)
  if (pathname === "/") return yield* HttpServerResponse.file(`${root}/tools/emulator.html`)
  const frames = (yield* files.readDirectory(`${out}/frames`)).filter((name) => name.endsWith(".png")).toSorted()
  if (pathname === "/latest") return HttpServerResponse.text(frames.at(-1) ?? "")
  const name = pathname.slice(1)
  return frames.includes(name)
    ? yield* HttpServerResponse.file(`${out}/frames/${name}`)
    : HttpServerResponse.empty({ status: 404 })
}).pipe(Effect.orDie)

const showPicco = Effect.gen(function* () {
  yield* picco
  yield* Effect.log(`Picco: http://localhost:${port}, and the app with it: http://localhost:${port}/app`)
  yield* HttpRouter.serve(HttpRouter.add("*", "*", page), { disableLogger: true }).pipe(
    Layer.provide(NodeHttpServer.layer(() => createServer(), { port, host: "127.0.0.1" })),
    Layer.launch
  )
}).pipe(Effect.scoped)

/** With the app as it is at paperside.app. */
export const runEmulator = Effect.gen(function* () {
  yield* buildSite
  yield* serveSite(link)
  yield* showPicco
}).pipe(Effect.scoped)

/** With the app from the source, which changes as it is edited. */
export const runApp = Effect.all([showPicco, run("pnpm", ["run", "dev", "--port", `${link}`], { cwd: pwa })], {
  concurrency: 2,
  discard: true
})
