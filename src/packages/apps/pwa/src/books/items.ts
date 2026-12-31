/** What is in a folder. */
import { library } from "@pwa/companion/library.ts"
import { folderOf, nameOf } from "@pwa/companion/paths.ts"
import { iphone } from "@pwa/iphone/store.ts"

export type Item = {
  readonly path: string
  readonly name: string
  readonly size: number
  readonly folder: boolean
  /** It opens at once, also without Picco. */
  readonly here: boolean
  /** Picco does not have it yet. */
  readonly waiting: boolean
}

const inOrder = (a: Item, b: Item) =>
  Number(b.folder) - Number(a.folder) || a.name.localeCompare(b.name, undefined, { numeric: true })

export const itemsIn = async (folder: string): Promise<ReadonlyArray<Item>> => {
  library.arrivals()
  const entries = library.entries()
  const books = new Map((await iphone.books().catch(() => [])).map((book) => [book.path, book]))
  const items = new Map<string, Item>()
  for (const { path, size, folder: isFolder } of entries) {
    const here = books.get(path)?.file.size === size
    items.set(path, { path, name: nameOf(path), size, folder: isFolder, here, waiting: false })
  }
  for (const { path, file, waiting } of books.values()) {
    if (!waiting || items.has(path)) continue
    items.set(path, { path, name: nameOf(path), size: file.size, folder: false, here: true, waiting })
  }
  return [...items.values()].filter((item) => folderOf(item.path) === folder).toSorted(inOrder)
}
