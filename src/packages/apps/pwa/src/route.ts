/** The page is in the address after `#`, so the back gesture works and the server sees one page. */
import { createSignal } from "solid-js"

const read = () => decodeURI(location.hash.slice(1)) || "/books"
const [route, setRoute] = createSignal(read())
addEventListener("hashchange", () => setRoute(read()))

export { route }
export const link = (path: string) => `#${encodeURI(path)}`

/** What follows `prefix` in the current address, or undefined on another page. */
export const within = (prefix: string) => {
  const path = route()
  return path === prefix || path.startsWith(`${prefix}/`) ? path.slice(prefix.length + 1) : undefined
}
