/** Opens every screen of the iPhone app in a browser and finds what is wrong with its grid. */
/// <reference lib="dom" />
/// <reference lib="dom.iterable" />
import { Effect, FileSystem, Schema } from "effect"
import type { BrowserContextOptions, Page } from "playwright-core"
import tokens from "@paperside/tokens" with { type: "json" }
import { GITHUB, registryOf } from "./apps.ts"
import { browser, buildServer, epub, runPicco, serveSite, syncs } from "./browser.ts"
import { iconsOff } from "./ink.ts"
import { cache, root, run } from "./project.ts"

class BadGrid extends Schema.TaggedError<BadGrid>()("BadGrid", { problems: Schema.Array(Schema.String) }) {
  override get message() {
    return `The grid is broken:\n${this.problems.join("\n")}`
  }
}

/** Runs in the page. `unit` is the grid in points, or 0 where larger text moves things off it. */
function audit(unit: number, finger: number) {
  const problems = new Set<string>()
  // While something is open over the page, only that can be used.
  const open = [...document.querySelectorAll("[role=dialog], [role=alertdialog], [role=menu]")].at(-1)
  const all = [...(open ?? document.body).querySelectorAll<HTMLElement | SVGElement>("*")].filter((element) => {
    const { width, height } = element.getBoundingClientRect()
    // What lies under an open book cannot be used either.
    if (element.closest("[inert]")) return false
    return width > 1 && height > 1 && element.checkVisibility({ opacityProperty: true, visibilityProperty: true })
  })
  const name = (element: Element) =>
    `<${element.tagName.toLowerCase()}> “${(element.getAttribute("aria-label") ?? element.textContent).trim().slice(0, 40)}”`
  const parents = (element: Element) => {
    const found = []
    for (let at = element.parentElement; at; at = at.parentElement) found.push(at)
    return found
  }
  /** What floats above the page has a grid of its own. */
  const layer = (element: Element) =>
    [element, ...parents(element)].find((at) => at === open || /fixed|sticky/.test(getComputedStyle(at).position)) ??
    document.body
  const scrolls = (element: Element) =>
    parents(element).some((at) => at !== document.body && getComputedStyle(at).overflowX !== "visible")
  /** Scrolled out of sight, like the button behind a row that is pulled to the left. */
  const aside = (element: Element) => {
    const box = element.getBoundingClientRect()
    return parents(element).some((at) => {
      const window = at.getBoundingClientRect()
      return (
        at !== document.body &&
        getComputedStyle(at).overflowX !== "visible" &&
        (box.left > window.right - 1 || box.right < window.left + 1)
      )
    })
  }
  const overlap = (one: DOMRect, other: DOMRect) =>
    Math.min(
      Math.min(one.right, other.right) - Math.max(one.left, other.left),
      Math.min(one.bottom, other.bottom) - Math.max(one.top, other.top)
    )

  if (open) {
    const { top, bottom } = open.getBoundingClientRect()
    if (top < 1 || bottom > innerHeight + 0.5) problems.add(`${name(open)} is higher than the screen`)
  }
  for (const element of all) {
    const { left, right } = element.getBoundingClientRect()
    if ((left < -0.5 || right > innerWidth + 0.5) && !scrolls(element)) {
      problems.add(`${name(element)} goes over the edge of the screen`)
    }
    const { overflowX, textOverflow } = getComputedStyle(element)
    const cut = /hidden|clip/.test(overflowX) && textOverflow !== "ellipsis"
    if (cut && element.scrollWidth > element.clientWidth + 1) problems.add(`${name(element)} is cut off`)
  }

  // A word may go on in the next line only if it needs most of the row, not if something beside it takes the room.
  for (const element of all) {
    const row = parents(element).find((at) => /flex|grid/.test(getComputedStyle(at).display))
    if (!row || /column/.test(getComputedStyle(row).flexDirection)) continue
    for (const node of element.childNodes) {
      if (!(node instanceof Text)) continue
      for (const { 0: word, index } of node.data.matchAll(/(?<!\S)\p{L}+(?!\S)/gu)) {
        const range = document.createRange()
        range.setStart(node, index)
        range.setEnd(node, index + word.length)
        const pieces = [...range.getClientRects()]
        const lines = new Set(pieces.map(({ top }) => Math.round(top)))
        const width = pieces.reduce((sum, piece) => sum + piece.width, 0)
        if (lines.size > 1 && width < row.clientWidth / 2)
          problems.add(`the word “${word}” is broken in ${name(element)}`)
      }
    }
  }

  // A picture at the start of a row needs air above and below, like the text beside it.
  for (const picture of all.filter((at) => at.matches("[data-in-row]"))) {
    const row = parents(picture).find((at) => at.matches("a, button"))
    if (!row) continue
    const [inner, outer] = [picture.getBoundingClientRect(), row.getBoundingClientRect()]
    const air = Math.min(inner.top - outer.top, outer.bottom - inner.bottom)
    if (air < 4) problems.add(`the picture of ${name(row)} touches the edge of its row`)
  }

  const controls =
    "a[href], button, input, select, textarea, [role=button], [role=switch], [role=radio], [role=menuitem]"
  const targets = [...new Set(all.filter((at) => at.matches(controls)).map((at) => at.closest("label") ?? at))].filter(
    (at) => !aside(at)
  )
  targets.forEach((one, at) => {
    const box = one.getBoundingClientRect()
    if (Math.min(box.width, box.height) < finger - 0.5) problems.add(`${name(one)} is too small for a finger`)
    for (const other of targets.slice(at + 1)) {
      if (layer(one) !== layer(other) || one.contains(other) || other.contains(one)) continue
      if (overlap(box, other.getBoundingClientRect()) > 1) problems.add(`${name(one)} and ${name(other)} overlap`)
    }
  })

  // Words below a button can be read neither there nor beside it.
  for (const element of all) {
    for (const node of element.childNodes) {
      if (!(node instanceof Text) || node.data.trim() === "" || aside(element)) continue
      const range = document.createRange()
      range.selectNodeContents(node)
      // Nobody sees what comes after the "…".
      const box = element.getBoundingClientRect()
      const cut = getComputedStyle(element).overflowX !== "visible"
      for (const { left, top, right, bottom } of range.getClientRects()) {
        if (cut && top > box.bottom - 1) continue
        const words = new DOMRect(left, top, Math.min(right, cut ? box.right : Infinity) - left, bottom - top)
        for (const target of targets) {
          if (layer(element) !== layer(target) || target.contains(element) || element.contains(target)) continue
          if (overlap(words, target.getBoundingClientRect()) > 1)
            problems.add(`${name(element)} goes below ${name(target)}`)
        }
      }
    }
  }

  // Only the window in front has a focus, so its styles are given to an attribute.
  const focused = document.createElement("style")
  focused.textContent = [...document.styleSheets]
    .flatMap((sheet) => [...sheet.cssRules])
    .map((rule) => rule.cssText.replaceAll(":focus-visible", "[data-focused]"))
    .join("\n")
  document.head.append(focused)
  for (const element of targets) {
    element.setAttribute("data-focused", "")
    const { outlineStyle, outlineWidth, outlineOffset } = getComputedStyle(element)
    const ring = outlineStyle === "none" ? 0 : parseFloat(outlineWidth) + parseFloat(outlineOffset)
    const box = element.getBoundingClientRect()
    const cut = parents(element).some((at) => {
      const window = at.getBoundingClientRect()
      return (
        at !== document.body &&
        at !== document.documentElement &&
        getComputedStyle(at).overflowX !== "visible" &&
        (box.left - ring < window.left - 0.5 ||
          box.right + ring > window.right + 0.5 ||
          box.top - ring < window.top - 0.5 ||
          box.bottom + ring > window.bottom + 0.5)
      )
    })
    if (ring > 0 && cut) problems.add(`the line around ${name(element)} is cut off when the keyboard is on it`)
    element.removeAttribute("data-focused")
  }
  focused.remove()

  const texts = all.flatMap((element) =>
    [...element.childNodes]
      .filter((node) => node instanceof Text && node.data.trim() !== "")
      .flatMap((node) => {
        const range = document.createRange()
        range.selectNodeContents(node)
        // What comes after the "…" is still there, but nobody sees it.
        const { right, bottom } = element.getBoundingClientRect()
        const cut = getComputedStyle(element).overflowY !== "visible"
        return [...range.getClientRects()]
          .filter((box) => !cut || box.top < bottom - 1)
          .map((box) => ({
            element,
            box: cut ? new DOMRect(box.left, box.top, Math.min(box.right, right) - box.left, box.height) : box
          }))
      })
  )
  texts.forEach((one, at) => {
    for (const other of texts.slice(at + 1)) {
      // The boxes of two lines can touch without the letters doing so.
      if (one.element === other.element || layer(one.element) !== layer(other.element)) continue
      if (overlap(one.box, other.box) > 5) problems.add(`${name(one.element)} is on top of ${name(other.element)}`)
    }
  })

  if (unit > 0) {
    /** Its place comes from its own width or value, not from the grid. */
    const free = (element: Element, solid: boolean) => {
      const parts = "[role=radiogroup], [role=switch], [role=group], [role=slider], [role=progressbar]"
      if (parents(element).some((at) => at.matches(parts)) || element.matches("[role=slider]")) return true
      if (!solid && getComputedStyle(element).textAlign === "center") return true
      const line = [element, ...parents(element)]
      return line.slice(solid ? 1 : 0, line.indexOf(layer(element) as HTMLElement) + 1).some((at) => {
        const style = getComputedStyle(at)
        const row = /flex/.test(style.display) && !/column/.test(style.flexDirection)
        const column = /flex/.test(style.display) && !row
        return (
          (/grid/.test(style.display) && /center/.test(style.justifyItems)) ||
          (row && /center/.test(style.justifyContent)) ||
          (column && /center/.test(style.alignItems))
        )
      })
    }
    const check = (element: Element, box: DOMRect, solid: boolean) => {
      if (free(element, solid)) return
      const place =
        layer(element) === document.body ? new DOMRect(0, 0, innerWidth, 0) : layer(element).getBoundingClientRect()
      if (aside(element)) return
      const middle = place.left + place.width / 2
      // A small one in the middle, like the grip of a sheet.
      if (box.width < place.width / 2 && Math.abs(box.left + box.width / 2 - middle) < 1) return
      const ends = getComputedStyle(element).textAlign === "end"
      const sides = [
        ...(box.left < middle && !ends ? [["left", box.left - place.left] as const] : []),
        ...(box.right > middle && (solid || ends || box.left > middle)
          ? [["right", place.right - box.right] as const]
          : [])
      ]
      for (const [side, distance] of sides) {
        const off = Math.abs(distance - Math.round(distance / unit) * unit)
        if (off > 0.6)
          problems.add(`${name(element)} is ${distance.toFixed(1)} from the ${side}, off the grid of ${unit}`)
      }
    }
    for (const { element, box } of texts) check(element, box, false)
    for (const element of all) {
      const { backgroundColor } = getComputedStyle(element)
      const solid = element.tagName === "svg" || !/^(transparent|rgba\(.*, 0\))$/.test(backgroundColor)
      if (solid) check(element, element.getBoundingClientRect(), true)
    }
  }
  return [...problems]
}

/** Apple's smallest size for a control. Its own switches are lower than 44 points. */
const FINGER = 28

/** iPhones from the smallest to the largest, and the common one with large text. */
const PHONES = [
  { width: 320, text: 17 },
  { width: 402, text: 17 },
  { width: 440, text: 17 },
  { width: 402, text: 23 }
]

const press = (title: string) =>
  `[...document.querySelectorAll("button, [role=button]")].find((at) => (at.getAttribute("aria-label") ?? at.textContent).trim() === ${JSON.stringify(
    title
  )})`

const settled = `Promise.all(document.getAnimations()
  // That of a sheet follows the finger, not the clock, and has no end.
  .filter((at) => at.timeline === document.timeline && at.effect.getComputedTiming().iterations !== Infinity)
  .map((at) => at.finished.catch(() => {})))`

/** Where the sheet, the menu or the alert is that is open. */
const place = `JSON.stringify([...document.querySelectorAll("[role=dialog], [role=alertdialog], [role=menu]")]
  .map((at) => at.getBoundingClientRect()))`

const examine = Effect.fn("examine")(function* (page: Page, url: string, button?: string, text = 17) {
  return yield* Effect.tryPromise(async () => {
    await page.goto("about:blank")
    await page.goto(url)
    if (text !== 17) await page.evaluate(`void (document.documentElement.style.font = "${text}px -apple-system")`)
    // `waitForFunction` breaks the policy of the app, which forbids to run text.
    const wait = async (ready: string, seconds: number) => {
      const until = Date.now() + 1000 * seconds
      while (Date.now() < until && !(await page.evaluate(ready))) await page.waitForTimeout(20)
    }
    // A book is unpacked before it can be read, which takes its time on the computers of GitHub.
    if (button !== undefined) await wait(`${press(button)} !== undefined`, 30)
    // The app asks the server for what it shows. Some screens say for ever that they wait for it.
    await wait(`!document.querySelector("[role=status]") && document.body.innerText.trim() !== ""`, 2)
    if (button !== undefined) await page.evaluate(`void ${press(button)}.click()`)
    // On a slow computer a sheet begins to move only some time after it was opened.
    for (let before = "", now = "-"; before !== now;) {
      before = now
      await page.waitForTimeout(100)
      await page.evaluate(settled)
      now = await page.evaluate<string>(place)
    }
    return await page.evaluate<Array<string>>(`(${audit})(${text === 17 ? tokens.spacing.xs : 0}, ${FINGER})`)
  })
})

const badPage = `data:text/html,<style>:focus-visible{outline:3px solid}</style><body style="margin:0;font:17px/22px system-ui">
  <p style="margin:0 0 0 16px">In line</p><p style="margin:0 0 0 19px">Not in line</p>
  <button style="position:absolute;left:16px;top:100px;width:20px;height:20px"></button>
  <a href="%23" style="position:absolute;left:16px;top:200px;width:100px;height:44px">One</a>
  <a href="%23" style="position:absolute;left:16px;top:220px;width:100px;height:44px">Two</a>
  <div style="width:900px;height:9px;background:red"></div>
  <div style="width:40px;overflow:hidden;white-space:nowrap">A text that does not fit</div>
  <b style="position:absolute;left:16px;top:300px">Below</b><i style="position:absolute;left:16px;top:302px">Above</i>
  <div style="position:absolute;left:16px;top:400px;overflow:hidden"><button style="width:100px;height:44px">Ring</button></div>
  <div style="position:absolute;left:16px;top:600px;width:300px;display:flex">
    <div style="width:40px;overflow-wrap:anywhere">Installed</div></div>
  <b style="position:absolute;left:16px;top:700px">Long title</b>
  <button style="position:absolute;left:32px;top:690px;width:44px;height:44px" aria-label="Over it"></button>
  <a href="%23" style="position:absolute;left:16px;top:500px;height:44px"><img data-in-row width="44" height="44"></a>`
const faults = [
  "goes below",
  "off the grid",
  "too small",
  "overlap",
  "over the edge",
  "cut off",
  "on top of",
  "the line around",
  "edge of its row",
  "is broken"
]

/** A card with names that are hard to fit. */
const makeCard = Effect.gen(function* () {
  const files = yield* FileSystem.FileSystem
  const card = `${cache}/grid/card`
  const long = "The Life and Strange Surprizing Adventures of Robinson Crusoe, of York, Mariner"
  yield* files.makeDirectory(`${card}/Fiction/${long}`, { recursive: true })
  for (const name of ["Dune.epub", `${long}.epub`, `${"Word".repeat(30)}.epub`]) {
    yield* files.writeFileString(`${card}/Fiction/${name}`, "book")
  }
  yield* files.writeFileString(`${card}/Fiction/${long}/Dune.epub`, "book")
  yield* files.writeFile(
    `${card}/Fiction/Read.epub`,
    epub([long, ...Array.from({ length: 40 }, (_, at) => `Chapter ${at + 1}`)])
  )
  yield* files.makeDirectory(`${card}/.paperside/apps/notes`, { recursive: true })
  yield* files.writeFileString(`${card}/.paperside/apps/notes.wasm`, "notes Notes 0.0.1")
  yield* files.writeFileString(`${card}/.paperside/apps/notes/long.txt`, `${long}\n\n- [ ] ${"Word".repeat(30)}\n`)
  return { card, long }
})

/** The first of four. */
const port = 8170

export const testGrid = Effect.gen(function* () {
  const { card, long } = yield* makeCard
  const gallery = `${cache}/grid/gallery`
  yield* Effect.all(
    [
      run("pnpm", ["exec", "vite", "build", "--outDir", gallery, "--emptyOutDir", "--logLevel", "warn"], {
        cwd: `${root}/src/packages/libs/ui`
      }),
      buildServer
    ],
    { concurrency: 2 }
  )
  const galleryPort = port - 1
  yield* serveSite(galleryPort, gallery)

  const page = `http://localhost:${galleryPort}/index.html`
  const screens: ReadonlyArray<readonly [name: string, at: string, button?: string]> = [
    ["Components", page],
    ["Menu", page, "View Options"],
    ["Action sheet", page, "Action sheet"],
    ["Form sheet", page, "Form sheet"],
    ["Prompt", page, "Prompt"],
    ["Alert", page, "Alert"],
    ["Books", "/#/books"],
    ["View of the books", "/#/books", "View Options"],
    ["Collections", "/#/collections"],
    ["New collection", "/#/collections", "New Collection"],
    ["Collection", `/#/collections/Fiction/${encodeURIComponent(long)}`],
    ["Empty collection", "/#/collections/Empty"],
    ["Book", "/#/books/Fiction/Read.epub?read"],
    ["Contents of a book", "/#/books/Fiction/Read.epub?read", "Contents"],
    ["Broken book", "/#/books/Fiction/Dune.epub?read"],
    ["Settings", "/#/settings"],
    ["Status", "/#/settings/status"],
    ["Software Update", "/#/settings/update"],
    ["Wi-Fi", "/#/settings/wifi"],
    ["Apps", "/#/apps"],
    ["Menu of the apps", "/#/apps", "More"],
    ["Registries", "/#/apps/registries"],
    ["New registry", "/#/apps/registries", "Add Registry"],
    ["App Books", "/#/apps/books"],
    ["Book Catalogs", "/#/apps/books/catalogs"],
    ["Reader settings", "/#/apps/books/Reader"],
    ["App with texts", "/#/apps/notes"],
    ["Text", "/#/apps/notes/long.txt"],
    ["Missing app", "/#/apps/gone"],
    ["Display settings", "/#/settings/reader/Display"],
    ["Frontlight", "/#/settings/reader/Frontlight"]
  ]
  /** Each problem once, with the phones that have it. */
  const problems = new Map<string, Array<string>>()
  const opened = yield* browser
  const openPage = (width: number, options: BrowserContextOptions = {}) =>
    Effect.acquireRelease(
      Effect.tryPromise(() => opened.newPage({ viewport: { width, height: 874 }, hasTouch: true, ...options })),
      (view) => Effect.promise(() => view.close())
    )
  const onPhone = ({ width, text }: (typeof PHONES)[number], index: number) =>
    Effect.gen(function* () {
      // Each has a Picco of its own.
      const own = port + index
      yield* serveSite(own)
      const address = yield* runPicco(card, own)
      const app = yield* openPage(width)
      const look = yield* openPage(width)
      yield* Effect.tryPromise(async () => {
        // The same on every computer, whatever there is for Picco today.
        const body = registryOf("0.1.0").list
        await app.route(GITHUB, (route) =>
          route.request().url().endsWith("/registry.json")
            ? route.fulfill({ body, headers: { "access-control-allow-origin": "*" } })
            : route.abort()
        )
        await app.goto(address)
        await syncs(app, "Connected, synced", 30)
      })
      // Only Safari has the page that installs the app.
      const safari = yield* openPage(width, { userAgent: "iPhone" })
      yield* Effect.tryPromise(() =>
        safari.addInitScript(() => void Object.defineProperty(navigator, "standalone", { value: false }))
      )
      const all = [["Installation", address, "Install", safari] as const, ...screens.map((one) => [...one] as const)]
      for (const [name, at, button, view = app] of all) {
        const url = at.startsWith("/") ? `http://localhost:${own}/app${at}` : at
        const found = yield* examine(view, url, button, text)
        const off = text === 17 ? yield* Effect.tryPromise(() => iconsOff(view, look)) : []
        for (const problem of [...found, ...off]) {
          const phones = problems.getOrInsert(`  ${name}: ${problem}`, [])
          phones.push(text === 17 ? `${width}` : `${width} with large text`)
        }
      }
    }).pipe(Effect.scoped)

  // The check itself has to work: it must find every fault of a bad page.
  const found = yield* examine(yield* openPage(402), badPage)
  const missed = faults.filter((fault) => !found.some((problem) => problem.includes(fault)))
  if (missed.length > 0)
    return yield* new BadGrid({ problems: missed.map((fault) => `  Not found on a bad page: ${fault}`) })

  yield* Effect.forEach(PHONES, onPhone, { concurrency: PHONES.length })
  if (problems.size > 0) {
    return yield* new BadGrid({
      problems: [...problems].map(([problem, phones]) => `${problem} (${phones.join(", ")})`)
    })
  }
  yield* Effect.log(`Grid: ${screens.length} screens on ${PHONES.length} phones`)
}).pipe(Effect.scoped)
