/**
 * The texts of apps, such as notes. They are written on Picco, and the iPhone keeps a copy: to read them anywhere, and to
 * bring them back to a new card.
 */
import { createSignal } from "solid-js"
import { iphone, type KeptText } from "@pwa/iphone/store.ts"
import { picco, PiccoError, run } from "@pwa/picco/picco.ts"
import { inTurn } from "./turns.ts"

const pathOf = (app: string, name: string) => `${app}/${name}`
const nameIn = (path: string) => path.slice(path.indexOf("/") + 1)

/** The variable is what counts, the signal is for what shows it. */
let kept: ReadonlyMap<string, KeptText> = new Map()
const [shown, setShown] = createSignal(kept)
const loaded = iphone.texts().then(
  (texts) => show(new Map([...texts.map((text) => [text.path, text] as const), ...kept])),
  () => {}
)

const show = (next: ReadonlyMap<string, KeptText>) => {
  kept = next
  setShown(next)
}
const keep = (text: KeptText) => {
  show(new Map(kept).set(text.path, text))
  return iphone.keepText(text)
}
const drop = (path: string) => {
  show(new Map([...kept].filter(([other]) => other !== path)))
  return iphone.dropText(path)
}

const ofApp = (app: string) => [...kept.values()].filter(({ path }) => path.startsWith(`${app}/`))

/** Picco has this one. If it was written on since it was deleted here, somebody wants to have it. */
const take = async (app: string, name: string, tag: string) => {
  const path = pathOf(app, name)
  const ours = kept.get(path)
  if (ours?.tag !== tag) return keep({ path, text: await run(picco.text(app, name)), tag, removed: false })
  if (!ours.removed) return
  await run(picco.removeText(app, name, tag))
  await drop(path)
}

/** Picco does not have this one: it was deleted there, or there is another card. */
const bring = async (app: string, ours: KeptText, isGone: boolean) => {
  if (ours.removed || isGone) return drop(ours.path)
  const tag = await run(picco.saveText(app, nameIn(ours.path), "", ours.text))
  // It can have been deleted here meanwhile.
  await keep({ ...(kept.get(ours.path) ?? ours), tag })
}

/** Another one has changed it in between. It comes the next time. */
const unlessChanged = (error: unknown) => {
  if (!(error instanceof PiccoError && [404, 409].includes(error.status))) throw error
}

/** Fails if Picco leaves. What is left comes the next time. */
const exchange = (app: string) =>
  inTurn(async () => {
    await loaded
    const there = await run(picco.texts(app))
    for (const { name, tag } of there.texts) await take(app, name, tag).catch(unlessChanged)
    const has = new Set(there.texts.map(({ name }) => pathOf(app, name)))
    const gone = new Set(there.gone.map((name) => pathOf(app, name)))
    for (const text of ofApp(app))
      if (!has.has(text.path)) await bring(app, text, gone.has(text.path)).catch(unlessChanged)
  })

const remove = async (app: string, name: string) => {
  const now = kept.get(pathOf(app, name))
  if (now) await keep({ ...now, removed: true })
}

/** A line without the signs that Picco shows as a box or as larger words. */
const wordsOf = (line: string) => line.replace(/^\s*(#+|- \[[ xX]\])\s*/, "").trim()

/** What its list shows: the first line, and the next one that says something. */
const headOf = (text: string) => {
  const [title = "Empty Note", note] = text.split("\n").map(wordsOf).filter(Boolean)
  return { title, note }
}

/** What its page shows. */
const linesOf = (text: string) =>
  text
    .split("\n")
    .map((line) => ({ text: wordsOf(line), done: /^\s*- \[([ xX])\]/.exec(line)?.[1]?.trim() }))
    .filter((line) => line.text !== "")
    .map(({ text, done }) => ({ text, done: done === undefined ? undefined : done !== "" }))

export const texts = {
  /** The newest first. */
  of: (app: string) =>
    [...shown().values()]
      .filter(({ path, removed }) => path.startsWith(`${app}/`) && !removed)
      .toSorted((one, other) => (one.path < other.path ? 1 : -1))
      .map(({ path, text }) => ({ name: nameIn(path), ...headOf(text) })),
  linesOf: (app: string, name: string) => {
    const text = shown().get(pathOf(app, name))
    return text && !text.removed ? linesOf(text.text) : undefined
  },
  waiting: () => [...shown().values()].filter(({ removed }) => removed).length,
  remove,
  exchange
}
