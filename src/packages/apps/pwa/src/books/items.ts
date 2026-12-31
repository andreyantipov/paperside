/** What is in a folder: as Picco tells it or, while it is away, as this iPhone has it. */
import { iphone, type KeptBook } from "@pwa/iphone/store.ts"
import { picco, PiccoError, run } from "@pwa/picco/picco.ts"
import type { Entry } from "@pwa/picco/schema.ts"

export type Item = Entry & {
  /** It opens without Picco. */
  readonly kept: boolean
  /** Picco does not have it yet. */
  readonly waiting: boolean
}

const byName = (a: Entry, b: Entry) =>
  Number(b.folder) - Number(a.folder) || a.name.localeCompare(b.name, undefined, { numeric: true })

const onIphone = (folder: string, books: ReadonlyArray<KeptBook>) => {
  const items = new Map<string, Item>()
  for (const { path, file, waiting } of books) {
    if (!path.startsWith(`${folder}/`)) continue
    const [name = "", ...deeper] = path.slice(folder.length + 1).split("/")
    const isFolder = deeper.length > 0
    items.set(name, { name, folder: isFolder, size: file.size, kept: !isFolder, waiting: waiting && !isFolder })
  }
  return [...items.values()]
}

const onPicco = async (folder: string, books: ReadonlyArray<KeptBook>) => {
  const entries = await run(picco.files(folder || "/"))
  const kept = new Map(books.filter((book) => !book.waiting).map((book) => [book.path, book.file.size]))
  return Promise.all(
    entries.map(async (entry): Promise<Item> => {
      const path = `${folder}/${entry.name}`
      const same = kept.get(path) === entry.size
      // Another book came under this name.
      if (kept.has(path) && !same) await iphone.dropBook(path)
      return { ...entry, kept: same, waiting: false }
    })
  )
}

export async function itemsIn(folder: string, away: boolean): Promise<ReadonlyArray<Item>> {
  const books = await iphone.books().catch(() => [])
  if (away) return onIphone(folder, books).toSorted(byName)
  try {
    return (await onPicco(folder, books)).toSorted(byName)
  } catch (error) {
    if (error instanceof PiccoError && error.status === 0) return onIphone(folder, books).toSorted(byName)
    throw error
  }
}
