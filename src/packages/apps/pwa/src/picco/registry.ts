/** The apps that there are for Picco. The iPhone gets them from GitHub, so Picco itself needs no internet. */
import { Schema } from "effect"
import { createSignal } from "solid-js"
import { recall } from "@pwa/recall.ts"
import { fetchFile } from "./fetching.ts"

/** The branch that `.github/workflows/release.yml` of `paperside-apps` writes. */
const SOURCE = "https://raw.githubusercontent.com/andreyantipov/paperside-apps/registry"
const HOUR = 3_600_000
/** After it did not work, since the internet can come back at any time. */
const SOON = 300_000

const Available = Schema.Struct({
  id: Schema.String,
  name: Schema.String,
  version: Schema.String,
  summary: Schema.String,
  icon: Schema.Array(Schema.String),
  file: Schema.String,
  size: Schema.Number,
  sha256: Schema.String
})
export type Available = typeof Available.Type
const Registry = Schema.Struct({ name: Schema.String, apps: Schema.Array(Available) })
const decode = Schema.decodeUnknownSync(Schema.fromJsonString(Registry))

const [registry, setRegistry] = createSignal(recall("registry", decode))
/** Nothing until the iPhone had the internet once. */
export const available = () => registry()?.apps

let nextCheck = 0
/** Without the internet there is nothing new, and nobody is told. */
export const checkForApps = async () => {
  if (Date.now() < nextCheck) return
  nextCheck = Date.now() + SOON
  const reply = await fetch(`${SOURCE}/registry.json`, { cache: "no-store" })
  if (!reply.ok) throw new Error("There are no apps yet.")
  const text = await reply.text()
  setRegistry(decode(text))
  localStorage.setItem("registry", text)
  nextCheck = Date.now() + HOUR
}

const sumOf = async (file: Blob) =>
  new Uint8Array(await crypto.subtle.digest("SHA-256", await file.arrayBuffer())).toHex()

export const downloadApp = async ({ file, size, sha256, name }: Available, onProgress: (part: number) => void) => {
  const app = await fetchFile(`${SOURCE}/${encodeURIComponent(file)}`, size, onProgress)
  // Safari can make the sum only once the app has its certificate. Before that there is still that of GitHub.
  if (globalThis.isSecureContext && (await sumOf(app)) !== sha256) {
    throw new Error(`${name} is not what the list of apps promises. Try again later.`)
  }
  return app
}
