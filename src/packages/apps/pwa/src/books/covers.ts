/** What a book is called, who wrote it and how it looks. */
import { BlobReader, Reader } from "@zip.js/zip.js/lib/zip-core.js"
import { iphone, type KeptCover } from "@pwa/iphone/store.ts"
import { PiccoError } from "@pwa/picco/picco.ts"
import type { Place } from "@pwa/picco/schema.ts"
import { openEpub } from "@pwa/reader/book.ts"
import type { Contributor, Text } from "foliate-js/epub.js"

export type Cover = Omit<KeptCover, "picture"> & { readonly picture: string | undefined }

/** Wide enough for two in a row on the largest iPhone. */
const WIDTH = 640

const textOf = (text: Text | null | undefined) =>
  (typeof text === "string" ? text : (Object.values(text ?? {})[0] ?? "")).trim()
const authorOf = (author: Contributor | ReadonlyArray<Contributor> | null | undefined) =>
  [author ?? []]
    .flat()
    .map((one) => textOf(typeof one === "string" ? one : one.name))
    .filter(Boolean)
    .join(", ")

const shrink = async (picture: Blob) => {
  const address = URL.createObjectURL(picture)
  try {
    const image = new Image()
    image.src = address
    await image.decode()
    const canvas = document.createElement("canvas")
    canvas.width = Math.min(WIDTH, image.naturalWidth)
    canvas.height = Math.round((canvas.width * image.naturalHeight) / image.naturalWidth)
    canvas.getContext("2d")!.drawImage(image, 0, 0, canvas.width, canvas.height)
    const small = await new Promise<Blob | null>((resolve) => canvas.toBlob(resolve, "image/jpeg", 0.85))
    return small && (await small.arrayBuffer())
  } finally {
    URL.revokeObjectURL(address)
  }
}

const describe = async (path: string, source: Reader<unknown>): Promise<KeptCover> => {
  const epub = await openEpub(source)
  try {
    const picture = await epub
      .getCover()
      .then((cover) => cover && shrink(cover))
      .catch(() => null)
    const { title, author } = epub.metadata
    const chapters = epub.sections.map((section) => (section.linear === "no" ? 0 : section.size))
    return { path, size: source.size, title: textOf(title), author: authorOf(author), picture, chapters }
  } finally {
    epub.destroy()
  }
}

const known = new Map<string, Cover>()
const show = ({ picture, ...cover }: KeptCover) => {
  const before = known.get(cover.path)
  if (before?.picture) URL.revokeObjectURL(before.picture)
  const shown = {
    ...cover,
    picture: picture ? URL.createObjectURL(new Blob([picture], { type: "image/jpeg" })) : undefined
  }
  known.set(cover.path, shown)
  return shown
}

let recalled: Promise<void> | undefined
/** Has the covers ready before the books are shown. */
export const recallCovers = () =>
  (recalled ??= iphone
    .covers()
    .then((covers) => covers.forEach(show))
    .catch(() => {}))

const learn = async (path: string, source: Reader<unknown>) => {
  const cover = await describe(path, source)
  await iphone.keepCover(cover).catch(() => {})
  return show(cover)
}

const find = async (path: string, size: number) => {
  const book = await iphone.book(path)
  return book?.file.size === size ? learn(path, new BlobReader(book.file)) : undefined
}

type Read = (from: number, most: number) => Promise<Uint8Array>
class Far extends Reader<Read> {
  readonly #read: Read
  constructor(size: number, read: Read) {
    super(read)
    this.size = size
    this.#read = read
  }
  override readUint8Array(from: number, most: number) {
    return this.#read(from, most)
  }
}

/** Nothing can be learned from them. */
const damaged = new Set<string>()
/** Asks a book that is not here for the few parts that tell of it. Tells whether it has said something new. */
export const describeFrom = async (path: string, size: number, read: Read) => {
  const name = `${path}/${size}`
  if (damaged.has(name) || known.get(path)?.size === size) return false
  try {
    await learn(path, new Far(size, read))
    return true
  } catch (error) {
    if (error instanceof PiccoError) throw error
    damaged.add(name)
    return false
  }
}

/** One book after another: each is unpacked in memory. */
let queue: Promise<unknown> = Promise.resolve()
export const coverOf = (path: string, size: number, kept: boolean) => {
  const cover = known.get(path)
  if (cover?.size === size) return cover
  if (!kept) return undefined
  const found = queue
    .then(() => (known.get(path)?.size === size ? known.get(path) : find(path, size)))
    .catch(() => undefined)
  queue = found
  return found
}

/** How much of the book is read, from 0 to 1. */
export const readUntil = ({ chapter, part }: Place, chapters: ReadonlyArray<number>) => {
  const sum = (sizes: ReadonlyArray<number>) => sizes.reduce((total, size) => total + size, 0)
  return Math.min(1, (sum(chapters.slice(0, chapter)) + part * (chapters[chapter] ?? 0)) / (sum(chapters) || 1))
}
