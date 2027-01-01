/**
 * The books, the same on the iPhone and on Picco. What is done here shows at once and is done on Picco when it is near;
 * what is new there comes by itself.
 */
import { Schema } from "effect"
import { createMemo, createSignal } from "solid-js"
import { describeFrom } from "@pwa/books/covers.ts"
import { iphone } from "@pwa/iphone/store.ts"
import { picco, PiccoError, run } from "@pwa/picco/picco.ts"
import { Library } from "@pwa/picco/schema.ts"
import { recall } from "@pwa/recall.ts"
import { download, setTurn } from "./downloads.ts"
import { canRead, isWithin, moved } from "./paths.ts"
import { inTurn } from "./turns.ts"

type Entries = Library["entries"]
type Task =
  /** With a size it is a book that Picco has perhaps: the answer to its upload was lost. */
  | { readonly kind: "remove"; readonly path: string; readonly size?: number }
  | { readonly kind: "move"; readonly from: string; readonly to: string }
  | { readonly kind: "folder"; readonly path: string }

const LIBRARY = "library"
const TASKS = "tasks"

/** As Picco has told it last. The variables are what counts, the signal is for what shows them. */
let known = recall(LIBRARY, Schema.decodeUnknownSync(Schema.fromJsonString(Library)))
let tasks = recall<ReadonlyArray<Task>>(TASKS, JSON.parse) ?? []

const applied = (entries: Entries, task: Task): Entries => {
  switch (task.kind) {
    case "remove":
      return entries.filter(
        ({ path, size }) => !isWithin(path, task.path) || (task.size !== undefined && size !== task.size)
      )
    case "move":
      return entries.map((entry) =>
        isWithin(entry.path, task.from) ? { ...entry, path: moved(entry.path, task.from, task.to) } : entry
      )
    case "folder":
      return entries.some(({ path }) => path === task.path)
        ? entries
        : entries.concat({ path: task.path, size: 0, folder: true, place: null })
  }
}
const current = () => tasks.reduce(applied, known?.entries ?? [])

const [entries, setEntries] = createSignal(current())
const [pending, setPending] = createSignal(tasks.length)
/** Changes when a file has come to the iPhone or has left it. */
const [arrivals, setArrivals] = createSignal(0)
const arrived = () => void setArrivals((count) => count + 1)

const show = () => {
  setEntries(current())
  setPending(tasks.length)
}
const learn = (library: Library) => {
  known = library
  localStorage.setItem(LIBRARY, JSON.stringify(library))
  show()
}
const keep = (next: ReadonlyArray<Task>) => {
  tasks = next
  localStorage.setItem(TASKS, JSON.stringify(next))
  show()
}

/** Another book can have this name there. */
const isThere = async (path: string, size: number) =>
  (await run(picco.library)).entries.some((entry) => entry.path === path && entry.size === size)

const perform = async (task: Task) => {
  switch (task.kind) {
    case "remove":
      if (task.size !== undefined && !(await isThere(task.path, task.size))) return
      return run(picco.removeFolder(task.path))
    case "move":
      return run(picco.move(task.from, task.to))
    case "folder":
      return run(picco.createFolder(task.path))
  }
}
const pathsOf = (task: Task) => (task.kind === "move" ? [task.from, task.to] : [task.path])
const touches = (one: Task, other: Task) =>
  pathsOf(one).some((path) => pathsOf(other).some((its) => isWithin(path, its) || isWithin(its, path)))

const isOpenThere = (error: unknown) => error instanceof PiccoError && error.status === 423

/** A book that is open on Picco waits until it is closed, and so does all that has to do with it. */
const performAll = async () => {
  const waiting: Array<Task> = []
  for (const task of tasks) {
    if (waiting.some((other) => touches(task, other))) {
      waiting.push(task)
      continue
    }
    try {
      await perform(task)
      if (known) known = { ...known, entries: applied(known.entries, task) }
    } catch (error) {
      if (isOpenThere(error)) {
        waiting.push(task)
        continue
      }
      if (error instanceof PiccoError && error.passes) throw error
      // It is done already, or cannot be done. What Picco has is asked for next.
    }
    keep(tasks.filter((one) => one !== task))
  }
}

const isGone = async (path: string) => {
  try {
    await run(picco.place(path))
    return false
  } catch (error) {
    if (error instanceof PiccoError && [400, 404].includes(error.status)) return true
    throw error
  }
}

/** Brings the books of the iPhone in line with those of Picco. */
const compare = async () => {
  const library = await run(picco.library)
  const sameCard = library.card === known?.card
  const there = new Map(tasks.reduce(applied, library.entries).map((entry) => [entry.path, entry]))
  for (const { path, file, waiting } of await iphone.books()) {
    if (waiting) continue
    const entry = there.get(path)
    if (entry?.size === file.size) continue
    // Another book has come under this name.
    if (entry) await iphone.dropBook(path)
    // A new card gets the books that the last one had.
    else if (!sameCard) await iphone.markBook(path, true)
    else if (await isGone(path)) await iphone.remove(path)
  }
  learn(library)
  arrived()
}

/** Does what waits, and learns what is new. Fails if Picco leaves. */
const exchange = () =>
  inTurn(async () => {
    await performAll()
    await compare()
  })

/** How many of the books there are on the iPhone, such as "3 of 4". */
export const booksHere = createMemo(async () => {
  arrivals()
  const books = entries().filter(({ path, folder }) => !folder && canRead(path))
  const here = new Set((await iphone.books()).map(({ path }) => path))
  return `${books.filter(({ path }) => here.has(path)).length} of ${books.length}`
})

let isFull = false
/**
 * Has every book on the iPhone, one after another, as long as there is room. Before the first one comes, the library
 * already shows how all of them look. Tells whether nothing is left to come.
 */
const bring = async () => {
  const have = new Set((await iphone.books()).map(({ path }) => path))
  // Picco knows a book under another name until that is changed there too.
  const isThere = (path: string) => known?.entries.some((entry) => entry.path === path) ?? false
  const missing = entries().filter(({ path, folder }) => !folder && canRead(path) && !have.has(path) && isThere(path))
  for (const { path, size } of missing) {
    if (await describeFrom(path, size, (from, most) => inTurn(() => run(picco.piece(path, from, most))))) arrived()
  }
  const all = missing.reduce((sum, { size }) => sum + size, 0)
  let before = 0
  for (const { path, size } of missing) {
    if (isFull) return true
    const isWanted = () => isThere(path) && current().some((entry) => entry.path === path && entry.size === size)
    if (!isWanted()) continue
    setTurn({ path, size, before, all })
    const file = await download(path, size)
    before += size
    if (!isWanted()) continue
    try {
      await iphone.keepBook({ path, file, waiting: false })
    } catch {
      isFull = true
    }
    arrived()
  }
  return true
}

let start = () => {}

const make = (task: Task) => {
  keep([...tasks, task])
  start()
}

export const library = {
  entries,
  pending,
  arrivals,
  arrived,
  has: (path: string) => current().some((entry) => entry.path === path),
  hasFolder: (path: string) => current().some((entry) => entry.path === path && entry.folder),
  sizeOf: (path: string) => current().find((entry) => entry.path === path)?.size,
  exchange,
  compare,
  bring,
  /** Called whenever there is something new to do. */
  onTask: (callback: () => void) => void (start = callback),

  /** An upload is complete. */
  add: (path: string, size: number) => {
    const others = known?.entries.filter((entry) => entry.path !== path) ?? []
    learn({ card: known?.card ?? "", entries: others.concat({ path, size, folder: false, place: null }) })
  },
  remove: async (path: string) => {
    await iphone.remove(path)
    // Now there may be room for another one.
    isFull = false
    make({ kind: "remove", path })
    arrived()
  },
  /** An upload is no longer wanted, but could have arrived. */
  forget: (path: string, size: number) => make({ kind: "remove", path, size }),
  move: async (from: string, to: string) => {
    await iphone.move(from, to)
    make({ kind: "move", from, to })
    arrived()
  },
  createFolder: (path: string) => make({ kind: "folder", path })
}
