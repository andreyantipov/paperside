import {
  Button,
  ContentsIcon,
  createSheet,
  FullPage,
  Group,
  messageOf,
  Notice,
  Row,
  Sheet,
  Spinner
} from "@paperside/ui"
import { Paginator } from "foliate-js/paginator.js"
import type { Target } from "foliate-js/epub.js"
import { createMemo, createSignal, Errored, For, Loading, onSettled, Show } from "solid-js"
import { picco, run } from "@pwa/picco/picco.ts"
import { type Book, openBook } from "./book.ts"

/** Under the styles of the book, and over them. */
const before = () => `html { font: ${getComputedStyle(document.documentElement).fontSize}/1.5 ui-serif, serif; }`
const after = `
  html { color-scheme: light dark; -webkit-text-size-adjust: 100%; }
  body { -webkit-hyphens: auto; hyphens: auto; }
  @media (prefers-color-scheme: dark) {
    body, body *:not(a) { color: inherit !important; background-color: transparent !important; }
  }`

type Place = {
  readonly chapter: string | undefined
  readonly progress: number
}

type Opened = {
  readonly chapters: Book["chapters"]
  readonly go: (href: string) => void
}

/** Where the reading of a book stopped, kept on the iPhone. */
const savedTarget = (path: string): Target | undefined => {
  const saved = localStorage.getItem(`place:${path}`)
  return saved ? JSON.parse(saved) : undefined
}
const saveTarget = (path: string, target: Target) => localStorage.setItem(`place:${path}`, JSON.stringify(target))

export function Reader(props: { path: string; back: string }) {
  const name = () =>
    props.path
      .split("/")
      .at(-1)!
      .replace(/\.epub$/i, "")
  const book = createMemo(async () => {
    const file = await run(picco.download(props.path))
    return openBook(file).catch((cause) => {
      throw new Error("The file is damaged or is not a book.", { cause })
    })
  })
  const [opened, setOpened] = createSignal<Opened>()
  const [place, setPlace] = createSignal<Place>()
  const contents = createSheet()
  const chapters = () => opened()?.chapters ?? []
  const title = () => chapters().find(({ href }) => href === place()?.chapter)?.title ?? name()

  return (
    <FullPage
      title={title()}
      back={props.back}
      note={place() ? `${Math.round(place()!.progress * 100)}%` : ""}
      action={
        <Show when={chapters().length > 0}>
          <Button kind="round" label="Contents" onPress={() => void contents.open()}>
            <ContentsIcon />
          </Button>
        </Show>
      }
    >
      <Errored
        fallback={(error, reset) => (
          <Notice title="The book did not open" text={messageOf(error())}>
            <Button onPress={reset}>Try Again</Button>
          </Notice>
        )}
      >
        <Loading fallback={<Spinner />}>
          <Pages book={book()} path={props.path} onOpen={setOpened} onPlace={setPlace} />
        </Loading>
      </Errored>
      <Sheet controller={contents} title={() => "Contents"}>
        {() => (
          <Group>
            <For each={chapters()}>
              {(chapter) => (
                <Row
                  title={chapter.title}
                  color={chapter.href === place()?.chapter ? "blue" : "label"}
                  onPress={() => {
                    opened()?.go(chapter.href)
                    contents.close()
                  }}
                />
              )}
            </For>
          </Group>
        )}
      </Sheet>
    </FullPage>
  )
}

/** The text itself. A swipe turns the page, and so does a tap at the side of it. */
function Pages(props: { book: Book; path: string; onOpen: (opened: Opened) => void; onPlace: (place: Place) => void }) {
  let root!: HTMLDivElement
  onSettled(() => {
    const { book, path } = props
    const { epub } = book
    const pages = new Paginator()
    pages.setAttribute("margin", "16px")
    pages.setAttribute("gap", "6%")
    if (!matchMedia("(prefers-reduced-motion: reduce)").matches) pages.setAttribute("animated", "")
    const go = (href: string) => {
      const target = epub.resolveHref(href)
      if (target) void pages.goTo(target)
    }
    const turn = (toRight: boolean) => void (toRight === (epub.dir !== "rtl") ? pages.next() : pages.prev())
    const onKey = ({ key }: KeyboardEvent) => {
      if (key === "ArrowRight" || key === "ArrowLeft") turn(key === "ArrowRight")
    }

    pages.addEventListener("load", (event) => {
      const { doc, index } = (event as CustomEvent<{ doc: Document; index: number }>).detail
      doc.addEventListener("keydown", onKey)
      // After a touch the pages settle, which would undo the turn of a tap. Only a swipe needs that.
      let swiped = false
      const watch = { capture: true, passive: true }
      doc.defaultView!.addEventListener("touchstart", () => (swiped = false), watch)
      doc.defaultView!.addEventListener("touchmove", () => (swiped = true), watch)
      doc.defaultView!.addEventListener("touchend", (touch) => swiped || touch.stopPropagation(), watch)
      doc.addEventListener("click", (click) => {
        const link = (click.target as Element).closest("a[href]")
        if (link) {
          click.preventDefault()
          const href = epub.sections[index]!.resolveHref(link.getAttribute("href")!)
          if (!epub.isExternal(href)) go(href)
          else if (/^https?:/i.test(href)) window.open(href, "_blank", "noopener")
          return
        }
        if (swiped || doc.getSelection()?.type === "Range") return
        // The pages of a chapter stand side by side in one wide document, which itself is as wide as one.
        const { width } = doc.documentElement.getBoundingClientRect()
        const side = (click.clientX % width) / width
        if (side < 1 / 3 || side > 2 / 3) turn(side > 2 / 3)
      })
    })
    pages.addEventListener("relocate", (event) => {
      const {
        index,
        range,
        fraction,
        size = 0
      } = (event as CustomEvent<{ index: number; range: Range | null; fraction: number; size?: number }>).detail
      // The middle of the page, so that rounding never leads to the one before it.
      saveTarget(path, { index, anchor: fraction + size / 2 })
      props.onPlace({ chapter: book.chapterAt(index, range), progress: book.progressAt(index, fraction, size) })
    })
    addEventListener("keydown", onKey)
    root.append(pages)
    pages.open(epub)
    pages.setStyles([before(), after])
    const saved = savedTarget(path)
    void (saved ? pages.goTo(saved) : pages.firstSection())
    props.onOpen({ chapters: book.chapters, go })

    return () => {
      removeEventListener("keydown", onKey)
      if (pages.getContents()) pages.destroy()
      pages.remove()
      epub.destroy()
    }
  })
  return <div ref={root} style={{ height: "100%" }} />
}
