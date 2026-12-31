/** New firmware for Picco. The iPhone gets it from GitHub, so Picco itself needs no internet. */
import { Schema } from "effect"
import { createSignal } from "solid-js"
import { recall } from "@pwa/recall.ts"

/** The branch that `.github/workflows/release.yml` writes. */
const SOURCE = "https://raw.githubusercontent.com/andreyantipov/paperside/firmware"
const HOUR = 3_600_000
/** After it did not work, since the internet can come back at any time. */
const SOON = 300_000

const Release = Schema.Struct({ version: Schema.String, file: Schema.String, size: Schema.Number })
export type Release = typeof Release.Type
const decode = Schema.decodeUnknownSync(Schema.fromJsonString(Release))

const [latest, setLatest] = createSignal(recall("latest", decode))
const [installed, setInstalled] = createSignal(recall("installed", String))
export { installed }

/** Picco has told its version. */
export const noteVersion = (version: string) => {
  if (version === installed()) return
  localStorage.setItem("installed", version)
  setInstalled(version)
}

const numbers = (version: string) => (version.match(/^\d+\.\d+\.\d+/)?.[0] ?? "0").split(".").map(Number)
export const isNewer = (one: string, other: string) => {
  const [ours, theirs] = [numbers(one), numbers(other)]
  const at = ours.findIndex((part, index) => part !== (theirs[index] ?? 0))
  return at >= 0 && ours[at]! > (theirs[at] ?? 0)
}

/** The release that Picco does not have yet. */
export const update = () => {
  const [release, version] = [latest(), installed()]
  return release && version && isNewer(release.version, version) ? release : undefined
}

let nextCheck = 0
/** Without the internet there is nothing new, and nobody is told. */
export const checkForUpdate = async (now = false) => {
  if (!now && Date.now() < nextCheck) return
  nextCheck = Date.now() + SOON
  const reply = await fetch(`${SOURCE}/latest.json`, { cache: "no-store" })
  if (!reply.ok) throw new Error("There is no release to compare with yet.")
  const text = await reply.text()
  setLatest(decode(text))
  localStorage.setItem("latest", text)
  nextCheck = Date.now() + HOUR
}

export const download = async (release: Release, onProgress: (part: number) => void) => {
  const reply = await fetch(`${SOURCE}/${encodeURIComponent(release.file)}`)
  if (!reply.ok || !reply.body) throw new Error("The update could not be downloaded.")
  const parts: Array<Uint8Array<ArrayBuffer>> = []
  let size = 0
  for (const reader = reply.body.getReader(); ;) {
    const { done, value } = await reader.read()
    if (done) break
    parts.push(value)
    size += value.length
    onProgress(size / release.size)
  }
  if (size !== release.size) throw new Error("The update did not arrive completely. Try again.")
  return new Blob(parts)
}
