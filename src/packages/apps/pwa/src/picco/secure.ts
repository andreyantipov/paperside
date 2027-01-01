/** HTTPS, for an iPhone that trusts the certificate of its Picco. */
import { picco, run } from "./picco.ts"

export const isSecure = () => location.protocol === "https:"

/**
 * The profile with the certificate and, for an iPhone in the network of Picco, with this network: it is joined by itself
 * from then on. Not a place that the router knows. Safari offers to install what comes from there.
 */
export const getProfile = () => location.assign("/paperside.mobileconfig")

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

/** Nothing if the iPhone does not trust the certificate. */
export const trustedAddress = async () => {
  const { secure } = await run(picco.status)
  return secure !== null && (await isTrusted(secure)) ? secure : undefined
}

/**
 * Only Safari can add an app to the Home Screen, and this is how another app opens an address in it. iOS knows this for
 * HTTPS only: `x-safari-http:` is an error. The certificate needs no Safari, an app on the Home Screen gets it as well.
 */
export const installInSafari = (address: string) => location.assign(`x-safari-${address}/#/install`)
