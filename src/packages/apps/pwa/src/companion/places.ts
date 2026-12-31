/** The iPhone and Picco take turns with a book, and each goes on where the other one stopped. */
import { createSignal } from "solid-js"
import { iphone, type KeptPlace } from "@pwa/iphone/store.ts"
import { picco, PiccoError, run } from "@pwa/picco/picco.ts"
import { away } from "@pwa/picco/presence.ts"
import type { Place } from "@pwa/picco/schema.ts"
import { library } from "./library.ts"
import { canRead } from "./paths.ts"
import { inTurn } from "./turns.ts"

/** Changes when Picco has brought a book further. */
const [arrivedPlaces, setArrivedPlaces] = createSignal(0)
export { arrivedPlaces }

const spotOf = ({ chapter, offset, part }: Place) => `${chapter}:${offset ?? part.toFixed(3)}`

const isFurther = (one: Place, other: Place) =>
  one.chapter !== other.chapter
    ? one.chapter > other.chapter
    : one.offset !== null && other.offset !== null
      ? one.offset > other.offset
      : one.part > other.part

const exchangeNow = async (path: string) => {
  const theirs = await run(picco.place(path))
  const ours = await iphone.place(path)
  const theyMoved = theirs !== null && spotOf(theirs) !== ours?.shared
  if (theirs && theyMoved && !(ours?.moved && isFurther(ours, theirs))) {
    await iphone.keepPlace({ path, ...theirs, moved: false, shared: spotOf(theirs) })
    return void setArrivedPlaces((count) => count + 1)
  }
  if (!ours?.moved) return
  await run(picco.savePlace(path, ours))
  // A page can have been turned meanwhile.
  const now = (await iphone.place(path)) ?? ours
  await iphone.keepPlace({ ...now, moved: spotOf(now) !== spotOf(ours), shared: spotOf(ours) })
}

/**
 * Both know the same place afterwards. If both were read meanwhile, the one that is further wins. Tells whether it is
 * done; if not, the iPhone keeps its place for the next time.
 */
export const exchangePlace = (path: string): Promise<boolean> => {
  const done = inTurn(async () => {
    if (away()) return false
    await exchangeNow(path)
    return true
  })
  // Without the book on Picco there is nothing to wait for.
  return done.catch((error: unknown) => !(error instanceof PiccoError && error.passes))
}

/** Only those that changed. `isNew` says that the library has just told the places of Picco. */
export const exchangePlaces = async (isNew: boolean) => {
  const ours = new Map((await iphone.places()).map((place) => [place.path, place]))
  let done = true
  for (const { path, place } of library.entries()) {
    if (!canRead(path)) continue
    const our = ours.get(path)
    if (our?.moved || (isNew && place && spotOf(place) !== our?.shared)) done = (await exchangePlace(path)) && done
  }
  return done
}

export const placeIn = (path: string): Promise<KeptPlace | undefined> => iphone.place(path).catch(() => undefined)

export const rememberPlace = async (path: string, place: Place) => {
  const shared = (await iphone.place(path))?.shared ?? ""
  await iphone.keepPlace({ path, ...place, moved: true, shared })
}
