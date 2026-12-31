/** Everything that the app can ask the reader. */
import { type Duration, Effect, ManagedRuntime, Schedule, Schema } from "effect"
import { FetchHttpClient, HttpClient, HttpClientRequest } from "effect/http"
import { meet } from "./presence.ts"
import { Catalog, Entry, Network, Place, Setting, Status } from "./schema.ts"

/** Its message is written for the person who holds the phone. */
export class PiccoError extends Schema.TaggedError<PiccoError>()("PiccoError", {
  message: Schema.String,
  status: Schema.Number
}) {}

const unreachable = () =>
  new PiccoError({ message: "The reader does not answer. Keep its iPhone screen open.", status: 0 })
const Refusal = Schema.fromJsonString(Schema.Struct({ error: Schema.String }))

const refusal = (status: number, text: string) =>
  Schema.decodeUnknownEffect(Refusal)(text).pipe(
    Effect.match({
      onSuccess: ({ error }) => error,
      onFailure: () => `The reader answered with error ${status}.`
    }),
    Effect.flatMap((message) => Effect.fail(new PiccoError({ message, status })))
  )

const send = Effect.fn("send")(function* (request: HttpClientRequest.HttpClientRequest) {
  const response = yield* HttpClient.execute(request).pipe(Effect.mapError(unreachable))
  const text = yield* response.text.pipe(Effect.mapError(unreachable))
  return response.status < 300 ? text : yield* refusal(response.status, text)
})

/** A reader that left its iPhone screen is silent, and the iPhone alone would wait for a minute. */
const within = (duration: Duration.Input) =>
  Effect.timeoutOrElse({ duration, orElse: () => Effect.fail(unreachable()) })
const inTime = within("8 seconds")

const get = <S extends Schema.ConstraintDecoder<unknown>>(schema: S, url: string) => {
  const decode = Schema.decodeUnknownEffect(Schema.fromJsonString(schema))
  return send(HttpClientRequest.get(url)).pipe(
    // Wi-Fi on the reader drops now and then; reading twice is harmless.
    Effect.retry({ schedule: Schedule.spaced("500 millis"), times: 2, while: (error) => error.status === 0 }),
    inTime,
    Effect.flatMap(decode),
    Effect.catchTag("SchemaError", () =>
      Effect.fail(new PiccoError({ message: "The reader sent something unexpected.", status: 500 }))
    )
  )
}

const change = (method: "POST" | "DELETE", url: string, body?: unknown, wait = inTime) => {
  const request = HttpClientRequest.make(method)(url)
  return send(body === undefined ? request : HttpClientRequest.bodyJsonUnsafe(request, body)).pipe(wait)
}

const query = (values: Record<string, string>) => new URLSearchParams(values).toString()
export const fileUrl = (path: string) => `/api/file?${query({ path })}`

const status = get(Status, "/api/status")
/** Whether it is near, without the patience that a real question deserves. */
const knock = send(HttpClientRequest.get("/api/status")).pipe(within("2 seconds"))

const files = (path: string) => get(Schema.Array(Entry), `/api/files?${query({ path })}`)
const removeFile = (path: string) => change("DELETE", fileUrl(path))
/** A folder can hold many books, and the reader answers when the last one is done. */
const manyBooks = within("2 minutes")
const removeFolder = (path: string) => change("DELETE", `/api/file?${query({ path, all: "1" })}`, undefined, manyBooks)
const createFolder = (path: string) => change("POST", `/api/folder?${query({ path })}`)
const move = (from: string, to: string) => change("POST", `/api/move?${query({ from, to })}`, undefined, manyBooks)

const download = Effect.fn("download")(function* (path: string) {
  const response = yield* HttpClient.execute(HttpClientRequest.get(fileUrl(path))).pipe(
    Effect.mapError(unreachable),
    inTime
  )
  if (response.status >= 300)
    return yield* refusal(response.status, yield* response.text.pipe(Effect.mapError(unreachable)))
  return new Uint8Array(yield* response.arrayBuffer.pipe(Effect.mapError(unreachable), manyBooks))
})

const placeUrl = (path: string) => `/api/place?${query({ path })}`
const place = (path: string) => get(Schema.NullOr(Place), placeUrl(path))
const savePlace = (path: string, { chapter, offset, part }: Place) =>
  change("POST", placeUrl(path), { chapter, offset, part })

/** A reader that is carried away in the middle of a book does not say so. */
const SILENCE = 20_000

/** `fetch` cannot tell how much it has sent, so this one uses XMLHttpRequest. */
const upload = (file: Blob, path: string, replace: boolean, onProgress: (part: number) => void) =>
  Effect.callback<void, PiccoError>((resume) => {
    const request = new XMLHttpRequest()
    request.open("PUT", `${fileUrl(path)}${replace ? "&replace=1" : ""}`)
    let silence: ReturnType<typeof setTimeout> | undefined
    const wait = () => {
      clearTimeout(silence)
      silence = setTimeout(() => request.abort(), SILENCE)
    }
    request.upload.addEventListener("progress", (event) => {
      wait()
      onProgress(event.loaded / event.total)
    })
    request.addEventListener("error", () => resume(Effect.fail(unreachable())))
    request.addEventListener("abort", () => resume(Effect.fail(unreachable())))
    request.addEventListener("load", () =>
      resume(request.status < 300 ? Effect.void : refusal(request.status, request.responseText))
    )
    request.addEventListener("loadend", () => clearTimeout(silence))
    request.send(file)
    wait()
    return Effect.sync(() => request.abort())
  })

const settings = get(Schema.Array(Setting), "/api/settings")
const changeSetting = (key: string, value: number | string) => change("POST", "/api/settings", { [key]: value })

const networks = get(Schema.Array(Network), "/api/wifi")
const addNetwork = (network: { ssid: string; password: string }) => change("POST", "/api/wifi", network)
const removeNetwork = (index: number) => change("DELETE", "/api/wifi", { index })

const catalogs = get(Schema.Array(Catalog), "/api/catalogs")
const addCatalog = (catalog: { name: string; url: string; username: string; password: string }) =>
  change("POST", "/api/catalogs", catalog)
const removeCatalog = (index: number) => change("DELETE", "/api/catalogs", { index })

export const picco = {
  status,
  knock,
  files,
  removeFile,
  removeFolder,
  download,
  createFolder,
  move,
  upload,
  place,
  savePlace,
  settings,
  changeSetting,
  networks,
  addNetwork,
  removeNetwork,
  catalogs,
  addCatalog,
  removeCatalog
}

const runtime = ManagedRuntime.make(FetchHttpClient.layer)
/** The bridge from Effect to Solid, which waits for promises by itself. */
export const run = async <A>(effect: Effect.Effect<A, PiccoError, HttpClient.HttpClient>) => {
  try {
    const result = await runtime.runPromise(effect)
    meet(true)
    return result
  } catch (error) {
    if (error instanceof PiccoError) meet(error.status !== 0)
    throw error
  }
}
