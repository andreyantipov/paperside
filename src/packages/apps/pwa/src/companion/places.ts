/** The iPhone and Picco take turns with a book, and each goes on where the other one stopped. */
import { iphone, type KeptPlace } from "@pwa/iphone/store.ts"
import { picco, run } from "@pwa/picco/picco.ts"
import { away } from "@pwa/picco/presence.ts"
import type { Place } from "@pwa/picco/schema.ts"
import { canRead } from "./uploads.ts"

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
    return iphone.keepPlace({ path, ...theirs, moved: false, shared: spotOf(theirs) })
  }
  if (!ours?.moved) return
  await run(picco.savePlace(path, ours))
  // A page can have been turned meanwhile.
  const now = (await iphone.place(path)) ?? ours
  await iphone.keepPlace({ ...now, moved: spotOf(now) !== spotOf(ours), shared: spotOf(ours) })
}

let queue: Promise<unknown> = Promise.resolve()

/** Both know the same place afterwards. If both were read meanwhile, the one that is further wins. */
export const exchangePlace = (path: string) => {
  const done = queue.then(() => (away() ? undefined : exchangeNow(path)))
  // Without Picco, or without the book on it, the iPhone keeps its place for the next time.
  queue = done.catch(() => {})
  return queue
}

export const exchangePlaces = async () => {
  const books = (await iphone.books()).filter((book) => !book.waiting && canRead(book.path))
  const moved = (await iphone.places()).filter((place) => place.moved)
  for (const path of new Set([...books, ...moved].map((item) => item.path))) await exchangePlace(path)
}

export const placeIn = (path: string): Promise<KeptPlace | undefined> => iphone.place(path).catch(() => undefined)

export const rememberPlace = async (path: string, place: Place) => {
  const shared = (await iphone.place(path))?.shared ?? ""
  await iphone.keepPlace({ path, ...place, moved: true, shared })
}
