/**
 * Books on their way to the reader. They are kept on the iPhone first, so without Picco they wait for it, also
 * when the app is closed. They go one after another, since the reader takes one at a time.
 */
import { createStore, flush } from "solid-js"
import { messageOf } from "@paperside/ui"
import { iphone } from "@pwa/iphone/store.ts"
import { picco, PiccoError, run } from "@pwa/picco/picco.ts"
import { away } from "@pwa/picco/presence.ts"
import { library } from "./library.ts"
import { canRead } from "./paths.ts"
import { inTurn } from "./turns.ts"

export type Upload = { readonly path: string; error: string }

const [uploads, setUploads] = createStore<Array<Upload>>([])

/** In case the iPhone has no room for a second copy. */
const chosen = new Map<string, Blob>()
const busy = new Map<string, Promise<void>>()

const isListed = (path: string) => uploads.some((upload) => upload.path === path)
const setError = (path: string, error: string) => {
  setUploads((all) => {
    const upload = all.find((item) => item.path === path)
    if (upload) upload.error = error
  })
  flush()
}
const list = (path: string) => {
  if (isListed(path)) return
  setUploads((all) => void all.push({ path, error: "" }))
  flush()
}
const unlist = (path: string) => {
  chosen.delete(path)
  setUploads((all) => all.filter((item) => item.path !== path))
  flush()
  library.arrived()
}

/**
 * The same for the same file, so that an upload goes on after the app was closed. A book is an archive, which ends
 * with the sums of everything in it.
 */
export const fingerprint = async (path: string, file: Blob) => {
  const EDGE = 65_536
  const parts = [new TextEncoder().encode(`${path} ${file.size} `), file.slice(0, EDGE), file.slice(-EDGE)]
  const bytes = new Uint8Array(await new Blob(parts).arrayBuffer())
  const sum = (seed: number) =>
    bytes.reduce((hash, byte) => Math.imul(hash ^ byte, 0x01000193) >>> 0, seed).toString(16)
  return `${sum(0x811c9dc5)}${sum(0x9e3779b9)}`
}

/** "Dune.epub", or "Dune 2.epub" if there is another one. */
const freeName = (path: string) => {
  const [, name = path, ending = ""] = /^(.*?)(\.[^./]+)?$/.exec(path) ?? []
  let free = path
  for (let count = 2; library.has(free) || isListed(free); count++) free = `${name} ${count}${ending}`
  return free
}

/** Whether Picco has it afterwards. The answer to an upload can get lost, and then the book is there already. */
const put = async (path: string, file: Blob): Promise<boolean> => {
  try {
    await run(picco.upload({ file, path, id: await fingerprint(path, file) }))
    return true
  } catch (error) {
    if (!(error instanceof PiccoError && error.status === 409)) throw error
    await library.compare()
    return library.sizeOf(path) === file.size
  }
}

const renameHere = async (from: string, to: string) => {
  const file = chosen.get(from)
  await iphone.move(from, to)
  unlist(from)
  if (file) chosen.set(to, file)
  list(to)
}

const send = async (path: string) => {
  try {
    const file = chosen.get(path) ?? (await iphone.book(path))?.file
    if (!file || away()) return
    if (!(await put(path, file))) {
      // Another book took this name on Picco meanwhile. Both stay.
      const free = freeName(path)
      return await renameHere(path, free)
    }
    // It was deleted or renamed here while it was on its way.
    if (!isListed(path)) return await library.remove(path)
    // First, so that a book is always in one of the two lists, also if the app is closed right now.
    library.add(path, file.size)
    // What the iPhone cannot show is only carried by it.
    await (canRead(path) ? iphone.markBook(path, false) : iphone.dropBook(path))
    unlist(path)
  } catch (error) {
    if (!(error instanceof PiccoError && error.passes)) setError(path, messageOf(error))
  }
}

const start = (path: string) => {
  const running = busy.get(path)
  if (running) return running
  if (uploads.some((upload) => upload.path === path && upload.error)) setError(path, "")
  const sending = inTurn(() => send(path)).finally(() => busy.delete(path))
  busy.set(path, sending)
  return sending
}

const add = async (files: ReadonlyArray<File>, folder: string) => {
  for (const file of files) {
    const wanted = `${folder}/${file.name}`
    // It is here already.
    if (library.sizeOf(wanted) === file.size) continue
    const path = freeName(wanted)
    chosen.set(path, file)
    list(path)
    try {
      await iphone.keepBook({ path, file, waiting: true })
      library.arrived()
    } catch (error) {
      if (away()) {
        setError(path, messageOf(error))
        continue
      }
    }
    if (!away()) void start(path)
  }
}

const sizeOf = async (path: string) => (chosen.get(path) ?? (await iphone.book(path))?.file)?.size

const dismiss = async (path: string) => {
  const size = await sizeOf(path)
  await iphone.remove(path)
  unlist(path)
  if (size !== undefined) library.forget(path, size)
}

const rename = async (from: string, to: string) => {
  const size = await sizeOf(from)
  await renameHere(from, to)
  if (size !== undefined) library.forget(from, size)
  if (!away()) void start(to)
}

/** Sends what waits, and tells whether all of it is there or has failed. */
const sendWaiting = async () => {
  for (const { path, waiting } of await iphone.books()) if (waiting) list(path)
  await Promise.all(uploads.filter((upload) => !upload.error).map(({ path }) => start(path)))
  return uploads.every(({ error }) => error)
}

export const transfer = { uploads, add, start, dismiss, rename, sendWaiting }
