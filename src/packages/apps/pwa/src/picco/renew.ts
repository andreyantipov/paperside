/**
 * The iPhone opens the app from its own copy, also when Picco is away. So after an update of the reader the app
 * itself has to fetch the new one. The page comes last: it names the others by version, and never finds an old one.
 *
 * Nothing here fetches "/". That would replace the copy of the page by one that iOS refuses to open from the Home
 * Screen, since it was not saved for a page. Only `reload` may save it.
 */
const partsOf = (page: string) => page.match(/\/app\.(?:js|css)\?v=\w+/g) ?? []

const take = async (url: string, cache: RequestCache) => {
  const reply = await fetch(url, { cache })
  if (!reply.ok) throw new Error(`${url}: ${reply.status}`)
  return reply.text()
}

export async function renew() {
  const parts = partsOf(await take("/?version", "no-store"))
  const newer = parts.filter((part) => !document.querySelector(`[src="${part}"], [href="${part}"]`))
  // Once is enough, even if the iPhone holds on to its old copy.
  if (newer.length === 0 || sessionStorage.getItem("renewed") === newer.join()) return
  for (const url of [...newer, "/manifest.webmanifest", "/icon.png"]) await take(url, "reload")
  sessionStorage.setItem("renewed", newer.join())
  location.reload()
}
