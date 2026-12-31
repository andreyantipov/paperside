/**
 * Books on their way to the reader. They are kept on the iPhone first, so without Picco they wait for it, also
 * when the app is closed. They go one after another, since the reader takes one at a time.
 */
import { createSignal, createStore, flush } from "solid-js"
import { messageOf } from "@paperside/ui"
import { iphone } from "@pwa/iphone/store.ts"
import { picco, PiccoError, run } from "@pwa/picco/picco.ts"
import { away } from "@pwa/picco/presence.ts"

export type Upload = {
  readonly path: string
  progress: number
  error: string
  exists: boolean
}

export const nameOf = (path: string) => path.slice(path.lastIndexOf("/") + 1)
export const folderOf = (path: string) => path.slice(0, path.lastIndexOf("/"))
export const canRead = (path: string) => path.toLowerCase().endsWith(".epub")

const [uploads, setUploads] = createStore<Array<Upload>>([])
/** Changes when a book was added or has arrived. */
const [arrivals, setArrivals] = createSignal(0)
const arrived = () => void setArrivals((count) => count + 1)

/** In case the iPhone has no room for a second copy. */
const chosen = new Map<string, Blob>()
const busy = new Set<string>()
let queue = Promise.resolve()

const update = (path: string, values: Partial<Upload>) =>
  setUploads((all) => {
    const upload = all.find((item) => item.path === path)
    if (upload) Object.assign(upload, values)
  })
const list = (path: string) =>
  setUploads((all) => {
    if (!all.some((item) => item.path === path)) all.push({ path, progress: 0, error: "", exists: false })
  })
const unlist = (path: string) => {
  chosen.delete(path)
  setUploads((all) => all.filter((item) => item.path !== path))
  arrived()
}

/** The answer to an upload can get lost, and then the book is there already. */
const isThere = async (path: string, size: number) =>
  (await run(picco.files(folderOf(path) || "/"))).some((entry) => entry.name === nameOf(path) && entry.size === size)

const send = async (path: string, replace: boolean) => {
  try {
    const file = chosen.get(path) ?? (await iphone.book(path))?.file
    if (!file || away()) return
    try {
      await run(picco.upload(file, path, replace, (progress) => update(path, { progress })))
    } catch (error) {
      const exists = error instanceof PiccoError && error.status === 409 && !replace
      if (!exists || !(await isThere(path, file.size))) {
        const waits = error instanceof PiccoError && error.status === 0
        return update(path, { error: waits ? "" : messageOf(error), exists, progress: 0 })
      }
    }
    // What the iPhone cannot show is only carried by it.
    await (canRead(path) ? iphone.keepBook({ path, file, waiting: false }) : iphone.dropBook(path)).catch(() => {})
    unlist(path)
  } catch (error) {
    update(path, { error: messageOf(error) })
  } finally {
    busy.delete(path)
  }
}

const start = (path: string, replace: boolean) => {
  if (busy.has(path)) return
  busy.add(path)
  update(path, { error: "", exists: false, progress: 0 })
  queue = queue.then(() => send(path, replace))
}

const add = async (files: ReadonlyArray<File>, folder: string) => {
  for (const file of files) {
    const path = `${folder}/${file.name}`
    chosen.set(path, file)
    list(path)
    try {
      await iphone.keepBook({ path, file, waiting: true })
      arrived()
      if (!away()) start(path, false)
    } catch (error) {
      if (away()) update(path, { error: messageOf(error) })
      else start(path, false)
    }
  }
}

const dismiss = async (path: string) => {
  await iphone.dropBook(path)
  unlist(path)
}

/** Sends what waits, and returns when all of it is there or has failed. */
const sendWaiting = async () => {
  for (const { path, waiting } of await iphone.books()) if (waiting) list(path)
  flush()
  for (const { path, error } of uploads) if (!error) start(path, false)
  await queue
}

export const transfer = { uploads, arrivals, add, start, dismiss, sendWaiting }
