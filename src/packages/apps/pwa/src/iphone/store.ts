/** What the app keeps on the iPhone, so that it is of use without Picco: books, and the place in each. */

export type KeptBook = {
  readonly path: string
  readonly file: Blob
  /** Picco does not have it yet. */
  readonly waiting: boolean
}

export type KeptPlace = {
  readonly path: string
  readonly chapter: number
  /** How many characters of the chapter come before the page. */
  readonly offset: number | null
  /** How much of the chapter is read, from 0 to 1. */
  readonly part: number
  /** The iPhone read on since both had the same place. */
  readonly moved: boolean
  /** The place that both had last, as `spotOf` writes it. */
  readonly shared: string
}

type Stores = { books: KeptBook; places: KeptPlace }

const answer = <T>(request: IDBRequest<T>) =>
  new Promise<T>((resolve, reject) => {
    request.addEventListener("success", () => resolve(request.result))
    request.addEventListener("error", () => reject(request.error))
  })

let opened: Promise<IDBDatabase> | undefined
const database = () => {
  opened ??= new Promise((resolve, reject) => {
    const request = indexedDB.open("paperside", 1)
    request.addEventListener("upgradeneeded", () => {
      request.result.createObjectStore("books", { keyPath: "path" })
      request.result.createObjectStore("places", { keyPath: "path" })
    })
    request.addEventListener("success", () => {
      resolve(request.result)
    })
    request.addEventListener("error", () => {
      opened = undefined
      reject(request.error)
    })
  })
  return opened
}

const names = ["books", "places"] as const
const begin = async (mode: IDBTransactionMode) => {
  try {
    return (await database()).transaction(names, mode)
  } catch {
    // The connection was lost while the app slept.
    opened = undefined
    return (await database()).transaction(names, mode)
  }
}

/** Everything in `work` is saved, or nothing. */
const change = async (work: (store: (name: keyof Stores) => IDBObjectStore) => Promise<unknown> | unknown) => {
  const transaction = await begin("readwrite")
  const done = new Promise<void>((resolve, reject) => {
    transaction.addEventListener("complete", () => resolve())
    transaction.addEventListener("abort", () =>
      reject(new Error("There is no room for it on this iPhone.", { cause: transaction.error }))
    )
  })
  await Promise.all([work((name) => transaction.objectStore(name)), done])
}

const reader =
  <Name extends keyof Stores>(name: Name) =>
  async (path: string): Promise<Stores[Name] | undefined> =>
    answer((await begin("readonly")).objectStore(name).get(path))
const all =
  <Name extends keyof Stores>(name: Name) =>
  async (): Promise<ReadonlyArray<Stores[Name]>> =>
    answer((await begin("readonly")).objectStore(name).getAll())

/** The thing itself, and what is in it if it is a folder. */
const within = (path: string, folder: string) => path === folder || path.startsWith(`${folder}/`)

/** Picco has renamed a file or a folder. */
const move = (from: string, to: string) =>
  change(async (store) => {
    for (const name of names) {
      for (const item of await answer<Array<KeptBook | KeptPlace>>(store(name).getAll())) {
        if (!within(item.path, from)) continue
        store(name).delete(item.path)
        store(name).put({ ...item, path: `${to}${item.path.slice(from.length)}` })
      }
    }
  })

const remove = (path: string) =>
  change(async (store) => {
    for (const name of names) {
      for (const key of await answer(store(name).getAllKeys())) {
        if (within(String(key), path)) store(name).delete(key)
      }
    }
  })

export const iphone = {
  book: reader("books"),
  books: all("books"),
  keepBook: (book: KeptBook) => change((store) => void store("books").put(book)),
  /** The place in it stays: the book can come back from Picco. */
  dropBook: (path: string) => change((store) => void store("books").delete(path)),
  place: reader("places"),
  places: all("places"),
  keepPlace: (place: KeptPlace) => change((store) => void store("places").put(place)),
  move,
  remove
}
