/** Opens an EPUB that is already in memory. */
import { unzipSync } from "fflate"
import { EPUB, type TocItem } from "foliate-js/epub.js"
import { SectionProgress, TOCProgress } from "foliate-js/progress.js"

export type Chapter = {
  readonly title: string
  readonly href: string
}

const flat = (items: ReadonlyArray<TocItem>): ReadonlyArray<Chapter> =>
  items.flatMap(({ label, href, subitems }) => [
    ...(href ? [{ title: label.trim() || "Untitled", href }] : []),
    ...flat(subitems ?? [])
  ])

/** Only what a page needs is unpacked, since a book with pictures is large. */
export async function openEpub(bytes: Uint8Array) {
  const sizes = new Map<string, number>()
  unzipSync(bytes, {
    filter: (file) => {
      sizes.set(file.name, file.originalSize)
      return false
    }
  })
  const read = async (name: string) =>
    sizes.has(name) ? unzipSync(bytes, { filter: (file) => file.name === name })[name]! : null
  return new EPUB({
    loadText: async (name) => {
      const file = await read(name)
      return file && new TextDecoder().decode(file)
    },
    loadBlob: async (name) => {
      const file = await read(name)
      return file && new Blob([new Uint8Array(file)])
    },
    getSize: (name) => sizes.get(name) ?? 0,
    // Safari hashes only on HTTPS, which Picco does not have. Without the hash a scrambled font
    // of a book is replaced by the usual one, instead of the book not opening at all.
    sha1: async () => new Uint8Array(20)
  }).init()
}

export type Book = Awaited<ReturnType<typeof openBook>>

export async function openBook(bytes: Uint8Array) {
  const epub = await openEpub(bytes)
  epub.transformTarget.addEventListener("load", (event) => {
    const { detail } = event as CustomEvent<{ isScript: boolean; allow: boolean }>
    if (detail.isScript) detail.allow = false
  })
  const toc = new TOCProgress()
  await toc.init({
    toc: epub.toc ?? [],
    ids: epub.sections.map((section) => section.id),
    splitHref: (href) => epub.splitTOCHref(href),
    getFragment: (document, id) => epub.getTOCFragment(document, id)
  })
  const progress = new SectionProgress(epub.sections, 1500, 1600)
  return {
    epub,
    chapters: flat(epub.toc ?? []),
    chapterAt: (index: number, range: Range | null) => toc.getProgress(index, range)?.href ?? undefined,
    /** How much of the book is read, from 0 to 1. */
    progressAt: (index: number, fraction: number, size: number) => progress.getProgress(index, fraction, size).fraction
  }
}
