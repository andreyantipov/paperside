/**
 * What the eye sees: the ink itself, not the boxes of the code. An icon can stand in the middle of its button by every
 * number and still look wrong, since what is drawn in it does not.
 */
/// <reference lib="dom" />
import { Effect, FileSystem, Schema } from "effect"
import type { Page } from "playwright-core"
import { browser, epub } from "./browser.ts"
import { firmware } from "./firmware.ts"
import { type Box, inkIn } from "./ink.ts"
import { cache, read } from "./project.ts"

class BadOptics extends Schema.TaggedError<BadOptics>()("BadOptics", { problems: Schema.Array(Schema.String) }) {
  override get message() {
    return `It does not look right:\n${this.problems.join("\n")}`
  }
}

const WIDTH = 480
/** As in `Signs.cpp`, without the line below it. */
const BAR = 46
const MARGIN = 24
/** A letter begins a little later than its box, and the last one ends a little earlier. */
const LOOSE = 4

type Screen = {
  readonly name: string
  readonly steps: ReadonlyArray<string>
  /** Down to where what is drawn goes from margin to margin. */
  readonly page?: number
  /** A menu hangs from the bar. */
  readonly hangs?: true
}

const home = "swipe:240,795,240,400"
const settings = [home, "wait-quiet:2", "touch:36,24", "wait-quiet:2", "touch:100,160", "wait-quiet:2"]
const back = "touch:40,72"
/** What to touch on Picco, one after the other. Each list is for a Picco of its own, so they run at the same time. */
const TOURS: ReadonlyArray<ReadonlyArray<Screen>> = [
  [
    { name: "sync", steps: [], page: 798 },
    { name: "code of the network", steps: ["touch:240,640"], page: 798 },
    { name: "menu", steps: ["touch:36,24"], hangs: true },
    { name: "settings", steps: ["touch:100,160"], page: 798 },
    { name: "display", steps: ["touch:200,135"], page: 798 },
    { name: "choices", steps: ["touch:200,135"], page: 798 },
    { name: "controls", steps: ["swipe:240,4,240,420"], page: 330 }
  ],
  [
    { name: "desktop", steps: [home] },
    { name: "books", steps: ["touch:190,712"] },
    { name: "menu of the books", steps: ["touch:95,24"], hangs: true },
    { name: "book", steps: ["touch:400,700", "wait-quiet:2", "touch:150,150"] },
    { name: "menu of the book", steps: ["touch:240,400"], hangs: true },
    { name: "text of the book", steps: ["touch:140,147"], hangs: true }
  ],
  // Every page of Settings, those with the radio as well: what nobody looks at is where it goes wrong.
  [
    { name: "reading", steps: [...settings, "touch:200,213"], page: 798 },
    { name: "font", steps: ["touch:200,135"], page: 798 },
    { name: "keys", steps: [back, back, "touch:200,291"], page: 798 },
    { name: "clock", steps: [back, "touch:200,525"], page: 798 },
    { name: "time zone", steps: ["touch:200,135"], page: 798 },
    { name: "about", steps: [back, back, "touch:200,681"], page: 798 },
    { name: "keyboard", steps: [back, "touch:200,369", "wait:10", "touch:200,135"], page: 400 }
  ],
  [
    { name: "looking for networks", steps: [...settings, "touch:200,369"] },
    { name: "networks", steps: ["wait:10"], page: 798 },
    { name: "remote", steps: [back, "touch:200,447"], page: 174 },
    { name: "update", steps: [back, "touch:200,603"] },
    { name: "update without a network", steps: ["wait:20"] }
  ]
]

/** Goes through the screens of the built firmware, and returns their pictures. */
const visit = Effect.fn("visit")(function* (screens: ReadonlyArray<Screen>, at: number) {
  const files = yield* FileSystem.FileSystem
  const out = `${cache}/optics/${at}`
  const [script, card] = [`${out}/steps.txt`, `${out}/card.img`]
  const book = `${out}/A book.epub`
  yield* files.makeDirectory(out, { recursive: true })
  // A card of its own: the emulator may have the other one open.
  yield* files.writeFile(book, epub(["One", "Two", "Three"]))
  yield* read("eink-qemu", ["sd", "new", card])
  yield* read("eink-qemu", ["sd", "put", card, book])
  const shots = screens.flatMap(({ steps }, number) => [...steps, "wait-quiet:2", `shot:${number}`])
  yield* files.writeFileString(script, `${["ready:120", ...shots].join("\n")}\n`)
  const machine = ["--machine", "picco", "--turbo", "--sleep", "off", "--sd", card]
  yield* read("eink-qemu", ["run", firmware, ...machine, "--out", `${out}/run`, "--script", script])
  return yield* Effect.forEach(screens, (screen, number) =>
    files
      .readFile(`${out}/run/shots/${number}.png`)
      .pipe(Effect.map((png) => ({ ...screen, png: Buffer.from(png).toString("base64") })))
  )
})

const sides = (ink: Box | undefined) => [ink?.left ?? 0, WIDTH - (ink?.right ?? WIDTH)] as const

const faultsOf = async (look: Page, { png, page, hangs }: Screen & { readonly png: string }) => {
  const problems: Array<string> = []
  const see = (...parts: ReadonlyArray<readonly [number, number, number, number]>) =>
    look.evaluate(inkIn, {
      png,
      parts: parts.map(([left, top, right, bottom]) => ({ left, top, right, bottom }))
    })
  // Above all words of the bar there is only the black behind what a menu hangs from.
  const [black, mark, end, all] = await see(
    [2, 2, 300, 7],
    [2, 2, 64, BAR - 2],
    [300, 2, WIDTH - 2, BAR - 2],
    [2, BAR + 4, WIDTH - 2, page ?? BAR + 6]
  )
  const middle = (what: string, ink: Box | undefined) => {
    const off = ink ? (ink.top + ink.bottom - BAR) / 2 : Infinity
    if (Math.abs(off) > 1.5) problems.push(`${what} is ${off} off the middle of the bar`)
  }
  const margins = (what: string, [left, right]: readonly [number, number]) => {
    if ([left, right].some((side) => side < MARGIN - 1 || side > MARGIN + LOOSE))
      problems.push(`${what} begins ${left} from the left and ends ${right} from the right, not ${MARGIN}`)
  }
  middle("the end of the bar", end)
  if (page !== undefined) margins("the page", sides(all))
  if (!hangs) {
    middle("the mark", mark)
    margins("the bar", [sides(mark)[0], sides(end)[1]])
    return problems
  }
  if (!black) return [...problems, "no menu is open"]
  const [inside, plate] = await see(
    [black.left + 1, 2, black.right - 1, BAR - 2],
    // Beside the first line of the menu, whose words begin further in.
    [black.left - 6, BAR + 10, black.left + 12, BAR + 12]
  )
  middle("what the menu hangs from", inside)
  const around = [(inside?.left ?? 0) - black.left, black.right - (inside?.right ?? 0)] as const
  if (Math.abs(around[0] - around[1]) > 2)
    problems.push(`what the menu hangs from has ${around[0]} before it and ${around[1]} after it`)
  if (plate?.left !== black.left)
    problems.push(`the menu begins at ${plate?.left}, and the black that it hangs from at ${black.left}`)
  const [words] = await see([black.left + 4, BAR + 6, black.left + 90, BAR + 66])
  const inset = (words?.left ?? 0) - black.left
  if (inset < MARGIN || inset > MARGIN + LOOSE)
    problems.push(`the words of the menu begin ${inset} from its edge, not ${MARGIN}`)
  return problems
}

export const testOptics = Effect.gen(function* () {
  const files = yield* FileSystem.FileSystem
  yield* files.remove(`${cache}/optics`, { recursive: true, force: true })
  const shots = (yield* Effect.forEach(TOURS, visit, { concurrency: TOURS.length })).flat()
  const opened = yield* browser
  const look = yield* Effect.tryPromise(() => opened.newPage())
  const found = yield* Effect.forEach(shots, (shot) =>
    Effect.tryPromise(() => faultsOf(look, shot)).pipe(
      Effect.map((problems) => problems.map((problem) => `  ${shot.name}: ${problem}`))
    )
  )
  const problems = found.flat()
  if (problems.length > 0) return yield* new BadOptics({ problems })
  yield* Effect.log(`Optics: ${shots.length} screens of Picco`)
}).pipe(Effect.scoped)
