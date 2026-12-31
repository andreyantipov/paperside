/** The parts of foliate-js that the reader uses. The library has no types of its own. */
declare module "foliate-js/epub.js" {
  export type TocItem = {
    readonly label: string
    readonly href: string | null
    readonly subitems?: ReadonlyArray<TocItem> | null
  }
  export type Target = {
    readonly index: number
    readonly anchor?: number | ((document: Document) => number | Element | Range | null)
  }
  export type Section = {
    readonly id: string
    readonly size: number
    readonly linear: string | null
    resolveHref(href: string): string
  }
  /** One text, or one for each language. */
  export type Text = string | Readonly<Record<string, string>>
  export type Contributor = string | { readonly name?: Text | null }
  export class EPUB {
    constructor(files: {
      loadText(name: string): Promise<string | null>
      loadBlob(name: string): Promise<Blob | null>
      getSize(name: string): number
      sha1(text: string): Promise<Uint8Array>
    })
    readonly metadata: {
      readonly title?: Text | null
      readonly author?: Contributor | ReadonlyArray<Contributor> | null
    }
    readonly dir: "ltr" | "rtl" | undefined
    readonly sections: ReadonlyArray<Section>
    readonly toc: ReadonlyArray<TocItem> | null | undefined
    readonly transformTarget: EventTarget
    init(): Promise<this>
    getCover(): Promise<Blob | null>
    resolveHref(href: string): Target | null
    splitTOCHref(href: string): ReadonlyArray<string>
    getTOCFragment(document: Document, id: string): Element | null
    isExternal(href: string): boolean
    destroy(): void
  }
}

declare module "foliate-js/progress.js" {
  import type { Section, TocItem } from "foliate-js/epub.js"
  export class TOCProgress {
    init(book: {
      toc: ReadonlyArray<TocItem>
      ids: ReadonlyArray<string>
      splitHref: (href: string) => ReadonlyArray<string>
      getFragment: (document: Document, id: string) => Element | null
    }): Promise<void>
    getProgress(index: number, range: Range | null): TocItem | null | undefined
  }
  export class SectionProgress {
    constructor(sections: ReadonlyArray<Section>, sizePerLocation: number, sizePerTime: number)
    getProgress(index: number, fraction: number, size: number): { readonly fraction: number }
  }
}

declare module "foliate-js/paginator.js" {
  import type { EPUB, Target } from "foliate-js/epub.js"
  export type Relocation = {
    readonly reason: "anchor" | "navigation" | "page" | "scroll" | "selection" | "snap"
    readonly index: number
    /** What can be seen. Missing on a page without text. */
    readonly range: Range | null
    readonly fraction: number
    readonly size?: number
  }
  export class Paginator extends HTMLElement {
    open(book: EPUB): void
    /** The first styles come before those of the book, the second ones after. */
    setStyles(styles: [string, string]): void
    goTo(target: Target): Promise<void>
    firstSection(): Promise<void>
    prev(): Promise<void>
    next(): Promise<void>
    getContents(): ReadonlyArray<{ readonly doc: Document }> | undefined
    destroy(): void
  }
}
