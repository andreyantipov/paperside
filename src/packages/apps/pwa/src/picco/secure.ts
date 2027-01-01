/** HTTPS, for an iPhone that trusts the certificate of its Picco. */
import { picco, run } from "./picco.ts"

export const isSecure = () => location.protocol === "https:"

/** Not a place that the router knows. Safari offers to install what comes from there. */
export const getCertificate = () => location.assign("/paperside.cer")

/** A site cannot ask what the iPhone trusts. It can only see whether a request gets through. */
const isTrusted = (address: string) =>
  fetch(`${address}/api/status`, { mode: "no-cors", cache: "no-store" }).then(
    () => true,
    () => false
  )

/** What the iPhone calls the one that has made the certificate, such as “Paperside 296C”. Two readers differ in it. */
export const nameOfAuthority = async () => {
  const reply = await fetch("/paperside.cer", { cache: "no-store" })
  const text = new TextDecoder("latin1").decode(await reply.arrayBuffer())
  return /Paperside [0-9A-F]{4}/.exec(text)?.[0]
}

/** Only Safari can add an app to the Home Screen, and this is how another app opens an address in it. */
export const installInSafari = async () => {
  const { secure } = await run(picco.status)
  const address = secure !== null && (await isTrusted(secure)) ? secure : location.origin
  location.assign(`x-safari-${address}/#/install`)
}

/** Goes on with HTTPS. Returns `false` if the iPhone does not trust the certificate. */
export const goOnSecurely = async () => {
  const { secure } = await run(picco.status)
  if (secure === null || !(await isTrusted(secure))) return false
  location.replace(`${secure}/`)
  return true
}
