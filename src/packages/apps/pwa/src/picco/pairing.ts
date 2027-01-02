/** Which Picco this app belongs to. The code that the iPhone has read on it is in the address, after `#`. */
import { recall } from "@pwa/recall.ts"
import { isInSafari } from "@pwa/safari.ts"

/** The fingerprint of its certificate, and the word that lets one phone in. */
const ADDRESS = /^#([\w-]{43})([\w-]{12})$/
const KEPT = "picco"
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

/** An icon has the same address each time, so its key stays. Only another code can be that of another Picco. */
const take = (): Pairing | undefined => {
  if (isInSafari) return undefined
  const kept = recall(KEPT, (text) => text.split(" ") as [address: string, key: string])
  const isNew = hasCode && location.hash !== kept?.[0]
  const [address, key] = isNew ? [location.hash, kept?.[1] ?? makeKey()] : (kept ?? [])
  // The app has pages of its own there.
  if (hasCode) history.replaceState(null, "", location.pathname)
  const [, print, code] = ADDRESS.exec(address ?? "") ?? []
  if (!print || !code || !key) return undefined
  if (isNew) localStorage.setItem(KEPT, `${address} ${key}`)
  return { print: bytesOf(print), code, key }
}

export const pairing = take()
