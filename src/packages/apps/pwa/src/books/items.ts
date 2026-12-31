/** Every book of the card, wherever it lies there. */
import { library } from "@pwa/companion/library.ts"
import { folderOf, isBook, nameOf } from "@pwa/companion/paths.ts"
import { iphone } from "@pwa/iphone/store.ts"

export type Item = {
  readonly path: string
  readonly name: string
  readonly size: number
  /** It opens at once, also without Picco. */
  readonly here: boolean
  /** Picco does not have it yet. */
  readonly waiting: boolean
}

const byName = (a: { readonly name: string }, b: { readonly name: string }) =>
  a.name.localeCompare(b.name, undefined, { numeric: true })

export const allBooks = async (): Promise<ReadonlyArray<Item>> => {
  library.arrivals()
  const entries = library.entries()
  const books = new Map((await iphone.books().catch(() => [])).map((book) => [book.path, book]))
  const items = new Map<string, Item>()
  for (const { path, size, folder } of entries) {
    if (folder || !isBook(path)) continue
    items.set(path, { path, name: nameOf(path), size, here: books.get(path)?.file.size === size, waiting: false })
  }
  for (const { path, file, waiting } of books.values()) {
    if (!waiting || items.has(path)) continue
    items.set(path, { path, name: nameOf(path), size: file.size, here: true, waiting })
  }
  return [...items.values()].toSorted(byName)
}

export type Collection = { readonly path: string; readonly name: string }

/** The folders with books. The others belong to the system, or nobody has put a book into them yet. */
export const collectionsOf = (books: ReadonlyArray<Item>): ReadonlyArray<Collection> =>
  [...new Set(books.map(({ path }) => folderOf(path)))]
    .filter((path) => path !== "")
    .map((path) => ({ path, name: nameOf(path) }))
    .toSorted(byName)
