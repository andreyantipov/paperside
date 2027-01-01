/** Opens an EPUB. */
import { BlobReader, configure, type FileEntry, type Reader, ZipReader } from "@zip.js/zip.js/lib/zip-core.js"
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

// Safari unpacks by itself, beside the page. The app allows no workers.
configure({ useWebWorkers: false })

/** Only what a page needs is read, so the book can also still be on Picco. */
export async function openEpub(source: Reader<unknown>) {
  const entries = await new ZipReader(source).getEntries()
  const files = new Map(
    entries.filter((entry): entry is FileEntry => !entry.directory).map((entry) => [entry.filename, entry])
  )
  const read = async (name: string) => (await files.get(name)?.arrayBuffer()) ?? null
  return new EPUB({
    loadText: async (name) => {
      const file = await read(name)
      return file && new TextDecoder().decode(file)
    },
    loadBlob: async (name) => {
      const file = await read(name)
      return file && new Blob([file])
    },
    getSize: (name) => files.get(name)?.uncompressedSize ?? 0,
    // Safari hashes only on HTTPS, which Picco does not have. Without the hash a scrambled font
    // of a book is replaced by the usual one, instead of the book not opening at all.
    sha1: async () => new Uint8Array(20)
  }).init()
}

export type Book = Awaited<ReturnType<typeof openBook>>

export async function openBook(file: Blob) {
  const epub = await openEpub(new BlobReader(file))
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
