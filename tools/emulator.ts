/**
 * Runs the built firmware in QEMU and shows its screen in the browser.
 *
 * The server in the firmware answers at `api`, so the app works with this Picco as with a real one:
 * the books it lists are on the card, and it is gone once Picco leaves the iPhone screen.
 */
import { createServer } from "node:http"
import { NodeHttpServer } from "@effect/platform-node"
import { Effect, FileSystem, Layer } from "effect"
import { HttpRouter, HttpServerRequest, HttpServerResponse } from "effect/http"
import { card, makeCard } from "./card.ts"
import { buildFirmware, firmware } from "./firmware.ts"
import { cache, read, root } from "./project.ts"

const out = `${cache}/emulator`
const port = 8137
const api = 8138

const qemu = (command: string, ...steps: ReadonlyArray<string>) =>
  read("eink-qemu", [command, "--session", out, ...steps])

/** What the home screen and the list of networks need to get the server running: iPhone, Join a Network. */
const openServer = ["touch:295,730", "wait-screen:10", "touch:240,145", "wait-log:Server started"]

const startPicco = Effect.gen(function* () {
  const files = yield* FileSystem.FileSystem
  if (!(yield* files.exists(`${firmware}/firmware.bin`))) yield* buildFirmware
  yield* makeCard
  // One that was left behind still holds the port and the card.
  yield* qemu("stop").pipe(Effect.ignore)
  yield* files.remove(out, { recursive: true, force: true })
  yield* read("eink-qemu", [
    "start",
    firmware,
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
    "ready",
    `hmp:hostfwd_add tcp:127.0.0.1:${api}-:80`,
    ...openServer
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
  if (pathname === "/") return yield* HttpServerResponse.file(`${root}/tools/emulator.html`)
  const frames = (yield* files.readDirectory(`${out}/frames`)).filter((name) => name.endsWith(".png")).toSorted()
  if (pathname === "/latest") return HttpServerResponse.text(frames.at(-1) ?? "")
  const name = pathname.slice(1)
  return frames.includes(name)
    ? yield* HttpServerResponse.file(`${out}/frames/${name}`)
    : HttpServerResponse.empty({ status: 404 })
}).pipe(Effect.orDie)

export const runEmulator = Effect.gen(function* () {
  yield* picco
  yield* Effect.log(`Picco: http://localhost:${port}`)
  yield* HttpRouter.serve(HttpRouter.add("*", "*", page), { disableLogger: true }).pipe(
    Layer.provide(NodeHttpServer.layer(() => createServer(), { port, host: "127.0.0.1" })),
    Layer.launch
  )
}).pipe(Effect.scoped)
