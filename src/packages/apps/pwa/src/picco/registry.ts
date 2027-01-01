/**
 * The apps that there are for Picco. They come from registries, which are repositories on GitHub with a branch
 * `registry`. `registries.json` of Paperside names those that everybody has, and others can be added. The iPhone gets all
 * of it, so Picco itself needs no internet.
 */
import known from "@paperside/registries"
import { Schema } from "effect"
import { createSignal } from "solid-js"
import { recall } from "@pwa/recall.ts"
import { fetchFile } from "./fetching.ts"

const GITHUB = "https://raw.githubusercontent.com"
const INDEX = `${GITHUB}/andreyantipov/paperside/main/src/packages/libs/registries/registries.json`
const HOUR = 3_600_000
/** After it did not work, since the internet can come back at any time. */
const SOON = 300_000

const App = Schema.Struct({
  id: Schema.String,
  name: Schema.String,
  version: Schema.String,
  summary: Schema.String,
  icon: Schema.Array(Schema.String),
  file: Schema.String,
  size: Schema.Number,
  sha256: Schema.String
})
const Registry = Schema.Struct({ name: Schema.String, apps: Schema.Array(App) })
const Index = Schema.Struct({ registries: Schema.Array(Schema.String) })
const Kept = Schema.Struct({
  /** The ones that everybody has. */
  index: Schema.Array(Schema.String),
  added: Schema.Array(Schema.String),
  removed: Schema.Array(Schema.String),
  /** What they had when the iPhone last had the internet, by their sources. */
  lists: Schema.Record(Schema.String, Registry)
})
type Kept = typeof Kept.Type

/** An app, and the registry that has it. */
export type Available = typeof App.Type & { readonly source: string }

const KEY = "registries"
/** The signal says it after the next flush, so what counts is the variable. */
let kept: Kept = recall(KEY, Schema.decodeUnknownSync(Schema.fromJsonString(Kept))) ?? {
  index: known.registries,
  added: [],
  removed: [],
  lists: {}
}
const [shown, setShown] = createSignal(kept)
const keep = (next: Partial<Kept>) => {
  kept = { ...kept, ...next }
  localStorage.setItem(KEY, JSON.stringify(kept))
  setShown(kept)
}

const sourcesOf = ({ index, added, removed }: Kept) =>
  [...new Set([...index, ...added])].filter((source) => !removed.includes(source))

/** All registries, by their sources. One without a name was never reached. */
export const registries = () => sourcesOf(shown()).map((source) => ({ source, name: shown().lists[source]?.name }))

/** What all of them have. Nothing until the iPhone had the internet once. */
const offers = (): ReadonlyArray<Available> | undefined => {
  const { lists } = shown()
  const sources = sourcesOf(shown()).filter((source) => lists[source])
  if (sources.length === 0) return undefined
  return sources.flatMap((source) => lists[source]!.apps.map((app) => ({ ...app, source })))
}

/** If two registries have the same app, the first one counts. */
export const available = () => offers()?.filter((app, at, all) => all.findIndex((other) => other.id === app.id) === at)

/** Once an app is on Picco, it only comes from where it came from. */
export const offerOf = (id: string, source: string | undefined) =>
  offers()?.find((app) => app.id === id && (source === undefined || app.source === source))

const read = async <T>(url: string, schema: Schema.Codec<T, string>) => {
  const reply = await fetch(url, { cache: "no-store" })
  if (!reply.ok) throw new Error("There is no registry of apps at this address.")
  return Schema.decodeUnknownSync(schema)(await reply.text())
}
const urlOf = (source: string, file: string) => `${GITHUB}/${source}/registry/${encodeURIComponent(file)}`
const load = async (source: string) => {
  const list = await read(urlOf(source, "registry.json"), Schema.fromJsonString(Registry))
  keep({ lists: { ...kept.lists, [source]: list } })
}

let nextCheck = 0
/** Without the internet there is nothing new, and nobody is told. */
export const checkForApps = async () => {
  if (Date.now() < nextCheck) return
  nextCheck = Date.now() + SOON
  // Until there is a newer one, that of the firmware counts.
  await read(INDEX, Schema.fromJsonString(Index)).then(
    ({ registries }) => keep({ index: registries }),
    () => {}
  )
  const results = await Promise.allSettled(sourcesOf(kept).map(load))
  if (results.every(({ status }) => status === "fulfilled")) nextCheck = Date.now() + HOUR
}

/** Takes `owner/name` and the address of the repository. */
export const addRegistry = async (address: string) => {
  const source = /^(?:https?:\/\/)?(?:www\.)?(?:github\.com\/)?([\w-]+\/[\w.-]+?)(?:\.git)?\/?$/.exec(
    address.trim()
  )?.[1]
  if (!source) throw new Error("Write it as on GitHub, such as owner/name.")
  await load(source).catch((error: unknown) => {
    throw error instanceof TypeError ? new Error("Your iPhone needs the internet for this.") : error
  })
  keep({
    added: [...kept.added.filter((other) => other !== source), source],
    removed: kept.removed.filter((other) => other !== source)
  })
}

/** Its apps stay on Picco, but nothing new comes for them. */
export const removeRegistry = (source: string) => {
  const { [source]: _, ...lists } = kept.lists
  keep({
    lists,
    added: kept.added.filter((other) => other !== source),
    removed: kept.index.includes(source) ? [...kept.removed, source] : kept.removed
  })
}

const sumOf = async (file: Blob) =>
  new Uint8Array(await crypto.subtle.digest("SHA-256", await file.arrayBuffer())).toHex()

export const downloadApp = async (app: Available, onProgress: (part: number) => void) => {
  const file = await fetchFile(urlOf(app.source, app.file), app.size, onProgress)
  // Safari can make the sum only once the app has its certificate. Before that there is still that of GitHub.
  if (globalThis.isSecureContext && (await sumOf(file)) !== app.sha256) {
    // The list can be older than the file, if the app was released again in the meantime.
    await load(app.source).catch(() => {})
    throw new Error(`${app.name} is not what the list of apps promises. Try again.`)
  }
  return file
}
