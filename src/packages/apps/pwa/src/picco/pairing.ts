/** Which Picco this app belongs to. The code that the iPhone has read on it is in the address, after `#`. */
import { isInSafari } from "@paperside/ui"
import { recall } from "@pwa/recall.ts"

/** The fingerprint of its certificate, and the word that lets one phone in. */
const ADDRESS = /^#([\w-]{43})([\w-]{12})$/
const KEPT = "picco"
/** What the icon said last. */
const SAID = "icon"
export const hasCode = ADDRESS.test(location.hash)

export type Pairing = {
  /** What only this Picco can prove. */
  readonly print: Uint8Array
  /** What this iPhone says to it. Picco remembers the key, which nobody else has. */
  readonly code: string
  readonly key: string
}

const bytesOf = (text: string) =>
  Uint8Array.from(atob(text.replaceAll("-", "+").replaceAll("_", "/")), (letter) => letter.charCodeAt(0))
const makeKey = () =>
  btoa(String.fromCharCode(...crypto.getRandomValues(new Uint8Array(24))))
    .replaceAll("+", "-")
    .replaceAll("/", "_")

const readKept = () => recall(KEPT, (text) => text.split(" ") as [address: string, key: string])

/** An icon has the same address each time. Only another code can be that of another Picco: here, or read by the app. */
const take = (): Pairing | undefined => {
  if (isInSafari) return undefined
  const kept = readKept()
  const said = recall(SAID, (text) => text) ?? kept?.[0]
  const isNew = hasCode && location.hash !== said
  const [address, key] = isNew ? [location.hash, kept?.[1] ?? makeKey()] : (kept ?? [])
  if (hasCode) {
    localStorage.setItem(SAID, location.hash)
    // The app has pages of its own there.
    history.replaceState(null, "", location.pathname)
  }
  const [, print, code] = ADDRESS.exec(address ?? "") ?? []
  if (!print || !code || !key) return undefined
  if (isNew) localStorage.setItem(KEPT, `${address} ${key}`)
  return { print: bytesOf(print), code, key }
}

export const pairing = take()

/** Goes with the Picco whose code this is, from a new start on. Any other text is no code. */
export const pairWith = (text: string) => {
  const at = text.indexOf("#")
  const address = text.slice(at)
  if (at < 0 || !ADDRESS.test(address)) return false
  localStorage.setItem(KEPT, `${address} ${readKept()?.[1] ?? makeKey()}`)
  location.reload()
  return true
}
