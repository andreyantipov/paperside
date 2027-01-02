/** Everything that the app can ask the reader. */
import { Duration, Effect, Layer, ManagedRuntime, Schedule, Schema, Stream } from "effect"
import { FetchHttpClient, HttpClient, HttpClientRequest } from "effect/http"
import { ask, fetchFromPicco, isStranger } from "./link.ts"
import { meet } from "./presence.ts"
import { Catalog, Entry, Installed, Library, Network, Part, Place, Setting, Status, Texts } from "./schema.ts"

/** Its message is written for the person who holds the phone. */
export class PiccoError extends Schema.TaggedError<PiccoError>()("PiccoError", {
  message: Schema.String,
  status: Schema.Number
}) {
  /** Nothing is wrong: Picco is away, has the book open or is busy, or has more of it than was thought. */
  get passes() {
    return [0, 416, 423, 503].includes(this.status)
  }
}

const unreachable = () =>
  new PiccoError({
    message: isStranger()
      ? "Picco does not know this app. Scan its code again."
      : "Picco is not connected. Turn on Sync there.",
    status: 0
  })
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

const SILENCE = Duration.seconds(8)
/** A reader that sleeps is silent, and the iPhone alone would wait for a minute. */
const within = (duration: Duration.Input) =>
  Effect.timeoutOrElse({ duration, orElse: () => Effect.fail(unreachable()) })
const inTime = within(SILENCE)

const getOnce = <S extends Schema.ConstraintDecoder<unknown>>(schema: S, url: string) => {
  const decode = Schema.decodeUnknownEffect(Schema.fromJsonString(schema))
  return send(HttpClientRequest.get(url)).pipe(
    Effect.flatMap(decode),
    Effect.catchTag("SchemaError", () =>
      Effect.fail(new PiccoError({ message: "The reader sent something unexpected.", status: 500 }))
    )
  )
}
const get = <S extends Schema.ConstraintDecoder<unknown>>(schema: S, url: string) =>
  getOnce(schema, url).pipe(
    // Wi-Fi on the reader drops now and then; reading twice is harmless.
    Effect.retry({ schedule: Schedule.spaced("500 millis"), times: 2, while: (error) => error.status === 0 }),
    inTime
  )

const change = (method: "POST" | "DELETE", url: string, body?: unknown, wait = inTime) => {
  const request = HttpClientRequest.make(method)(url)
  return send(body === undefined ? request : HttpClientRequest.bodyJsonUnsafe(request, body)).pipe(wait)
}

const query = (values: Record<string, string>) => new URLSearchParams(values).toString()
const fileUrl = (path: string) => `/api/file?${query({ path })}`

const status = get(Status, "/api/status")
/** Whether it is near, without the patience that a real question deserves. */
const knock = getOnce(Status, "/api/status").pipe(within("4 seconds"))

/** An answer that can take long. It may, as long as more of it comes: a reader that is carried away falls silent. */
const getLong = Effect.fn("getLong")(function* (url: string) {
  const response = yield* HttpClient.execute(HttpClientRequest.get(url)).pipe(Effect.mapError(unreachable), inTime)
  if (response.status >= 300)
    return yield* refusal(response.status, yield* response.text.pipe(Effect.mapError(unreachable), inTime))
  return yield* response.stream.pipe(
    Stream.mapError(unreachable),
    Stream.timeoutOrElse({ duration: SILENCE, orElse: () => Stream.fail(unreachable()) }),
    Stream.mkUint8Array
  )
})

/** In minutes, as a clock on the wall says it: before UTC they are more. */
const offsetAt = (time: number) => -new Date(time).getTimezoneOffset()
const HALF_A_YEAR = Duration.toMillis("182 days")
/** Picco has no other way to know the time. What it is in half a year tells whether there is a summer time. */
const setClock = Effect.suspend(() => {
  const now = Date.now()
  const time = { now: Math.round(now / 1000), offset: offsetAt(now), later: offsetAt(now + HALF_A_YEAR) }
  return change("POST", "/api/clock", time)
})

const library = getLong("/api/library").pipe(
  Effect.flatMap((bytes) =>
    Schema.decodeUnknownEffect(Schema.fromJsonString(Library))(new TextDecoder().decode(bytes))
  ),
  Effect.catchTag("SchemaError", () =>
    Effect.fail(new PiccoError({ message: "The reader sent something unexpected.", status: 500 }))
  )
)
const files = (path: string) => get(Schema.Array(Entry), `/api/files?${query({ path })}`)
const removeFile = (path: string) => change("DELETE", fileUrl(path))
/** A folder can hold many books, and the reader answers when the last one is done. Asking again goes on with them. */
const manyBooks = within("30 seconds")
const removeFolder = (path: string) => change("DELETE", `/api/file?${query({ path, all: "1" })}`, undefined, manyBooks)
const createFolder = (path: string) => change("POST", `/api/folder?${query({ path })}`)
const move = (from: string, to: string) => change("POST", `/api/move?${query({ from, to })}`, undefined, manyBooks)

/** Reading twice is harmless. */
const piece = (path: string, from: number, most: number) =>
  getLong(`${fileUrl(path)}&${query({ from: `${from}`, most: `${most}` })}`).pipe(
    Effect.retry({ schedule: Schedule.spaced("500 millis"), times: 2, while: (error) => error.status === 0 })
  )

const placeUrl = (path: string) => `/api/place?${query({ path })}`
const place = (path: string) => get(Schema.NullOr(Place), placeUrl(path))
const savePlace = (path: string, { chapter, offset, part }: Place) =>
  change("POST", placeUrl(path), { chapter, offset, part })

type Upload = {
  readonly file: Blob
  /** Firmware and an app have none: Picco installs them. */
  readonly path?: string
  readonly isApp?: boolean
  readonly replace?: boolean
  /** Names what is in the file. */
  readonly id: string
  readonly onProgress?: (part: number) => void
}

const sendFrom = (from: number, { file, path, isApp, replace, id, onProgress }: Upload) =>
  Effect.callback<Response, PiccoError>((resume, signal) => {
    const stopping = new AbortController()
    let silence: ReturnType<typeof setTimeout> | undefined
    const wait = () => {
      clearTimeout(silence)
      silence = setTimeout(() => stopping.abort(), Duration.toMillis(SILENCE))
    }
    signal.addEventListener("abort", () => stopping.abort())
    const part = query({ id, from: `${from}`, size: `${file.size}`, ...(replace ? { replace: "1" } : {}) })
    const url = path === undefined ? `/api/${isApp ? "apps" : "part"}?${part}` : `${fileUrl(path)}&${part}`
    const onSent = (bytes: number) => {
      wait()
      onProgress?.((from + bytes) / file.size)
    }
    wait()
    ask({ method: "PUT", url, body: file.slice(from), signal: stopping.signal, onSent })
      .then(
        (response) => resume(Effect.succeed(response)),
        () => resume(Effect.fail(unreachable()))
      )
      .finally(() => clearTimeout(silence))
  }).pipe(
    Effect.flatMap((response) =>
      Effect.tryPromise({ try: () => response.text(), catch: unreachable }).pipe(
        Effect.flatMap((text) => (response.ok ? Effect.void : refusal(response.status, text)))
      )
    )
  )

/** Goes on where the last try was cut. */
const upload = Effect.fn("upload")(function* (upload: Upload) {
  const { size } = yield* get(Part, `/api/part?${query({ id: upload.id })}`)
  yield* sendFrom(size <= upload.file.size ? size : 0, upload)
})

const install = (id: string) => change("POST", `/api/update?${query({ id })}`, undefined, within("2 minutes"))

const apps = get(Schema.Array(Installed), "/api/apps")
/** Before it is installed, it has come as an upload with this id. */
const installApp = (id: string) => change("POST", `/api/apps?${query({ id })}`)
const removeApp = (app: string) => change("DELETE", `/api/apps?${query({ app })}`, undefined, within("30 seconds"))

const texts = (app: string) => get(Texts, `/api/texts?${query({ app })}`)
const textUrl = (app: string, name: string, tag = "") => `/api/text?${query({ app, name, tag })}`
const text = (app: string, name: string) => send(HttpClientRequest.get(textUrl(app, name))).pipe(inTime)
const Saved = Schema.fromJsonString(Schema.Struct({ tag: Schema.String }))
/** `tag` is that of the text which this one replaces. Picco refuses if it has another one by now. */
const saveText = (app: string, name: string, tag: string, text: string) =>
  send(HttpClientRequest.bodyText(HttpClientRequest.make("PUT")(textUrl(app, name, tag)), text)).pipe(
    inTime,
    Effect.flatMap(Schema.decodeUnknownEffect(Saved)),
    Effect.map((saved) => saved.tag),
    Effect.catchTag("SchemaError", () =>
      Effect.fail(new PiccoError({ message: "The reader sent something unexpected.", status: 500 }))
    )
  )
const removeText = (app: string, name: string, tag: string) => change("DELETE", textUrl(app, name, tag))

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
  setClock,
  library,
  files,
  removeFile,
  removeFolder,
  piece,
  createFolder,
  move,
  upload,
  install,
  place,
  savePlace,
  apps,
  installApp,
  removeApp,
  texts,
  text,
  saveText,
  removeText,
  settings,
  changeSetting,
  networks,
  addNetwork,
  removeNetwork,
  catalogs,
  addCatalog,
  removeCatalog
}

const runtime = ManagedRuntime.make(
  FetchHttpClient.layer.pipe(Layer.provide(Layer.succeed(FetchHttpClient.Fetch, fetchFromPicco)))
)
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
