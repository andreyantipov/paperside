/** HTTPS, for an iPhone that trusts the certificate of its Picco. */
import { createMemo, onSettled } from "solid-js"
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

/** Goes on with HTTPS as soon as that works. Returns the address, or nothing if there is no better one. */
export const useSecureAddress = () => {
  const address = createMemo(async () => (isSecure() ? null : (await run(picco.status)).secure))
  onSettled(() => {
    const look = async () => {
      const { secure } = await run(picco.status)
      if (secure !== null && (await isTrusted(secure))) location.replace(`${secure}/`)
    }
    // Picco may be away. The next look finds it.
    const lookAgain = () => void (!isSecure() && !document.hidden && look().catch(() => {}))
    // The iPhone comes back from its settings.
    document.addEventListener("visibilitychange", lookAgain)
    lookAgain()
    return () => document.removeEventListener("visibilitychange", lookAgain)
  })
  return address
}
