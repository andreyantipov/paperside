import {
  Button,
  ContentsIcon,
  createPull,
  createSheet,
  FullPage,
  Group,
  messageOf,
  Notice,
  Progress,
  type Pull,
  Row,
  Sheet,
  Spinner
} from "@paperside/ui"
import { Paginator, type Relocation } from "foliate-js/paginator.js"
import type { Target } from "foliate-js/epub.js"
import { useNavigate } from "@solidjs/router"
import { createMemo, createSignal, Errored, For, Loading, onSettled, Show } from "solid-js"
import { download, partOf } from "@pwa/companion/downloads.ts"
import { library } from "@pwa/companion/library.ts"
import { exchangePlace, placeIn, rememberPlace } from "@pwa/companion/places.ts"
import { iphone } from "@pwa/iphone/store.ts"
import { away } from "@pwa/picco/presence.ts"
import type { Place } from "@pwa/picco/schema.ts"
import { arrival } from "@pwa/turn.ts"
import { type Book, openBook } from "./book.ts"
import { lengthOfChapter, letterAt, offsetOf } from "./text.ts"

/** Under the styles of the book, and over them. */
const before = () => `html { font: ${getComputedStyle(document.documentElement).fontSize}/1.5 ui-serif, serif; }`
const after = `
  html { color-scheme: light dark; -webkit-text-size-adjust: 100%; }
  /* The paper is that of the app, without a seam around the text. */
  html, body { background: transparent !important; }
  body { -webkit-hyphens: auto; hyphens: auto; }
  @media (prefers-color-scheme: dark) {
    body, body *:not(a) { color: inherit !important; background-color: transparent !important; }
  }`

type Position = {
  readonly chapter: string | undefined
  readonly progress: number
}

type Opened = {
  readonly chapters: Book["chapters"]
  readonly go: (href: string) => void
}

/** The copy on the iPhone, or the one from Picco, which then stays here. */
const load = async (path: string) => {
  const kept = await iphone.book(path).catch(() => undefined)
  if (kept) return kept.file
  if (away()) throw new Error("It is still on its way to this iPhone, and comes as soon as Picco is near.")
  const size = library.sizeOf(path)
  if (size === undefined) throw new Error("It is no longer on Picco.")
  const file = await download(path, size)
  // Without room for it on the iPhone it can still be read now.
  await iphone.keepBook({ path, file, waiting: false }).catch(() => {})
  library.arrived()
  return file
}

/** Picco may have been read since. It has as long to say so as the cover takes to open: the text is here already. */
const latestPlace = async (path: string) => {
  if (!away()) await Promise.race([exchangePlace(path), new Promise((resolve) => setTimeout(resolve, 500))])
  return placeIn(path)
}

const targetOf = ({ chapter, offset, part }: Place, chapters: number): Target =>
  // The end of the book, as Picco writes it.
  chapter >= chapters
    ? { index: chapters - 1, anchor: 1 }
    : { index: chapter, anchor: (document) => (offset === null ? part : (letterAt(document, offset) ?? part)) }

/** A chapter that asks for a new page stands on one already. Safari would put an empty page in front of it. */
const startAtOnce = (document: Document) => {
  const nodes = document.createTreeWalker(document.body, NodeFilter.SHOW_ELEMENT | NodeFilter.SHOW_TEXT)
  while (nodes.nextNode()) {
    const node = nodes.currentNode
    if (node.nodeType === Node.TEXT_NODE) {
      if (node.textContent!.trim()) return
    } else (node as HTMLElement).style.setProperty("break-before", "auto", "important")
  }
}

/** How long a page is looked at before Picco hears of it. */
const PAUSE = 3000

export function Reader(props: { path: string; back: string }) {
  const name = () =>
    props.path
      .split("/")
      .at(-1)!
      .replace(/\.epub$/i, "")
  const book = createMemo(async () => {
    const { path } = props
    const open = async () => {
      const file = await load(path)
      return openBook(file).catch((cause) => {
        throw new Error("The file is damaged or is not a book.", { cause })
      })
    }
    // The text is laid out once the cover is open: at the same time it would make it stutter.
    const [opened, saved] = await Promise.all([open(), latestPlace(path), arrival()])
    return { ...opened, saved }
  })
  const [opened, setOpened] = createSignal<Opened>()
  const [place, setPlace] = createSignal<Position>()
  const contents = createSheet()
  const navigate = useNavigate()
  const pull = createPull(() => navigate(props.back))
  const chapters = () => opened()?.chapters ?? []
  const title = () => chapters().find(({ href }) => href === place()?.chapter)?.title ?? name()

  return (
    <FullPage
      title={title()}
      back={props.back}
      pull={pull}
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
        <Loading fallback={<Arriving path={props.path} />}>
          <Pages book={book()} path={props.path} pull={pull} onOpen={setOpened} onPlace={setPlace} />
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

/** A book that is not on the iPhone yet can take a minute. */
const Arriving = (props: { path: string }) => (
  <Show when={partOf(props.path)} fallback={<Spinner />}>
    {(part) => (
      <Notice title="On Its Way" text="Keep Picco near. What has come stays on this iPhone.">
        <Progress label="On its way" value={part()} />
      </Notice>
    )}
  </Show>
)

/** The text itself. A swipe turns the page, and so does a tap at the side of it. */
function Pages(props: {
  book: Book & { saved: Place | undefined }
  path: string
  pull: Pull
  onOpen: (opened: Opened) => void
  onPlace: (place: Position) => void
}) {
  let root!: HTMLDivElement
  /** The text comes softly after the cover, not at once. */
  const [isLaidOut, setLaidOut] = createSignal(false)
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
      startAtOnce(doc)
      doc.addEventListener("keydown", onKey)
      // After a touch the pages settle, which would undo the turn of a tap. Only a swipe needs that.
      let swiped = false
      props.pull.watch(doc.defaultView!)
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
    let place = book.saved
    let settled = false
    let timer: ReturnType<typeof setTimeout> | undefined
    let kept: Promise<unknown> = Promise.resolve()
    const share = () => {
      clearTimeout(timer)
      timer = undefined
      void kept.then(() => exchangePlace(path))
    }
    const shareNow = () => void (timer && document.hidden && share())
    const remember = ({ reason, index, range, fraction }: Relocation) => {
      // Opening a book or turning the phone is not reading.
      if (reason === "anchor") return
      if (!settled) return void (settled = true)
      const chapter = range?.startContainer.ownerDocument ?? pages.getContents()?.[0]?.doc
      if (!chapter) return
      const from = range
        ? offsetOf(chapter, range.startContainer, range.startOffset)
        : Math.round(fraction * lengthOfChapter(chapter))
      const to = range ? offsetOf(chapter, range.endContainer, range.endOffset) : from
      const same = place?.chapter === index && place.offset !== null && from <= place.offset && place.offset <= to
      if (same) return
      place = { chapter: index, offset: from, part: Math.min(Math.max(fraction, 0), 1) }
      kept = rememberPlace(path, place).catch(() => {})
      clearTimeout(timer)
      timer = setTimeout(share, PAUSE)
    }
    pages.addEventListener("relocate", (event) => {
      const { detail } = event as CustomEvent<Relocation>
      const { index, range, fraction, size = 0 } = detail
      remember(detail)
      setLaidOut(true)
      const progress = book.progressAt(index, fraction, size)
      // It is not known before the pages are laid out.
      if (Number.isFinite(progress)) props.onPlace({ chapter: book.chapterAt(index, range), progress })
    })
    document.addEventListener("visibilitychange", shareNow)
    addEventListener("keydown", onKey)
    root.append(pages)
    pages.open(epub)
    pages.setStyles([before(), after])
    void (place ? pages.goTo(targetOf(place, epub.sections.length)) : pages.firstSection())
    props.onOpen({ chapters: book.chapters, go })

    return () => {
      removeEventListener("keydown", onKey)
      document.removeEventListener("visibilitychange", shareNow)
      if (timer) share()
      if (pages.getContents()) pages.destroy()
      pages.remove()
      epub.destroy()
    }
  })
  return (
    <div ref={root} style={{ height: "100%", opacity: isLaidOut() ? 1 : 0, transition: "opacity 0.25s ease-out" }} />
  )
}
