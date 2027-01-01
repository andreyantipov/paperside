/** What the app keeps on the iPhone, so that it is of use without Picco: books, their covers, and the place in each. */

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

/** What a book says about itself. It is kept longer than the book, for the list of what is on Picco. */
export type KeptCover = {
  readonly path: string
  /** Of the file, to notice another book under the same name. */
  readonly size: number
  readonly title: string
  readonly author: string
  /** Its bytes: a picture that Safari keeps as a file can be missing when it is shown. */
  readonly picture: ArrayBuffer | null
  /** How long each chapter is. */
  readonly chapters: ReadonlyArray<number>
}

/** Some bytes of a book that is not here as a whole. Its path is that of the book, its size and where they begin. */
type KeptPiece = { readonly path: string; readonly bytes: ArrayBuffer }

/** An app on its way to Picco. Its path is its id. */
export type KeptApp = { readonly path: string; readonly version: string; readonly file: Blob }

/** A text of an app. Its path is the id of the app and the name of the text. */
export type KeptText = {
  readonly path: string
  readonly text: string
  /** What both had last, and its tag on Picco. Without a tag Picco never had it. */
  readonly shared: string
  readonly tag: string
  /** What went to Picco last. It may have it although its answer never came. */
  readonly sent?: string
  /** It was deleted here, and Picco still has it. */
  readonly removed: boolean
}

type Stores = {
  books: KeptBook
  places: KeptPlace
  covers: KeptCover
  pieces: KeptPiece
  apps: KeptApp
  texts: KeptText
}

const answer = <T>(request: IDBRequest<T>) =>
  new Promise<T>((resolve, reject) => {
    request.addEventListener("success", () => resolve(request.result))
    request.addEventListener("error", () => reject(request.error))
  })

/** What belongs to books goes with them when they are renamed or deleted. */
const ofBooks = ["books", "places", "covers", "pieces"] as const
const names = [...ofBooks, "apps", "texts"] as const

let opened: Promise<IDBDatabase> | undefined
const database = () => {
  opened ??= new Promise((resolve, reject) => {
    const request = indexedDB.open("paperside", 5)
    request.addEventListener("upgradeneeded", ({ oldVersion }) => {
      const { result } = request
      // Older ones were kept as files. They are drawn again from the books.
      if (oldVersion < 3 && result.objectStoreNames.contains("covers")) result.deleteObjectStore("covers")
      for (const name of names) {
        if (!result.objectStoreNames.contains(name)) result.createObjectStore(name, { keyPath: "path" })
      }
    })
    request.addEventListener("success", () => {
      // Otherwise a newer app in another window could not start.
      request.result.addEventListener("versionchange", () => request.result.close())
      resolve(request.result)
    })
    request.addEventListener("error", () => {
      opened = undefined
      reject(request.error)
    })
  })
  return opened
}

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

/** Safari does not save a file again that it has read from here. */
const copyOf = async (file: Blob) => new Blob([await file.arrayBuffer()], { type: file.type })

/** The thing itself, and what is in it if it is a folder. */
const within = (path: string, folder: string) => path === folder || path.startsWith(`${folder}/`)

/** Picco has renamed a file or a folder. */
const move = async (from: string, to: string) => {
  const mine = <T extends { readonly path: string }>(items: ReadonlyArray<T>) =>
    items.filter((item) => within(item.path, from))
  const found = {
    books: await Promise.all(
      mine(await all("books")()).map(async (book) => ({ ...book, file: await copyOf(book.file) }))
    ),
    places: mine(await all("places")()),
    covers: mine(await all("covers")()),
    pieces: mine(await all("pieces")())
  }
  await change((store) => {
    for (const name of ofBooks) {
      for (const item of found[name]) {
        store(name).delete(item.path)
        store(name).put({ ...item, path: `${to}${item.path.slice(from.length)}` })
      }
    }
  })
}

const remove = (path: string) =>
  change(async (store) => {
    for (const name of ofBooks) {
      for (const key of await answer(store(name).getAllKeys())) {
        if (within(String(key), path)) store(name).delete(key)
      }
    }
  })

/** All keys that begin with this. */
const below = (start: string) => IDBKeyRange.bound(start, `${start}\uffff`)

/** With the whole book here, its pieces are of no use. */
const keepBook = (book: KeptBook) =>
  change((store) => {
    store("books").put(book)
    store("pieces").delete(below(`${book.path}/`))
  })

/** What is here of a book of this size, from its start on. */
const pieces = async (path: string, size: number) => {
  const found = await answer((await begin("readonly")).objectStore("pieces").getAll(below(`${path}/${size}/`)))
  return (found as ReadonlyArray<KeptPiece>).map(({ bytes }) => bytes)
}
const keepPiece = (path: string, size: number, from: number, bytes: ArrayBuffer) =>
  change((store) => void store("pieces").put({ path: `${path}/${size}/${`${from}`.padStart(12, "0")}`, bytes }))

const markBook = async (path: string, waiting: boolean) => {
  const book = await reader("books")(path)
  if (book) await keepBook({ path, file: await copyOf(book.file), waiting })
}

export const iphone = {
  book: reader("books"),
  books: all("books"),
  keepBook,
  pieces,
  keepPiece,
  markBook,
  /** The place in it stays: the book can come back from Picco. */
  dropBook: (path: string) => change((store) => void store("books").delete(path)),
  covers: all("covers"),
  keepCover: (cover: KeptCover) => change((store) => void store("covers").put(cover)),
  place: reader("places"),
  places: all("places"),
  keepPlace: (place: KeptPlace) => change((store) => void store("places").put(place)),
  apps: all("apps"),
  keepApp: (app: KeptApp) => change((store) => void store("apps").put(app)),
  dropApp: (path: string) => change((store) => void store("apps").delete(path)),
  texts: all("texts"),
  keepText: (text: KeptText) => change((store) => void store("texts").put(text)),
  dropText: (path: string) => change((store) => void store("texts").delete(path)),
  move,
  remove
}
