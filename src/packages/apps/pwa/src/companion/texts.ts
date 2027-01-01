/**
 * The texts of apps, such as notes. They are written here, also without Picco, and both have the same ones once it is
 * near. Nothing is lost if a text was changed on both.
 */
import { createSignal } from "solid-js"
import { iphone, type KeptText } from "@pwa/iphone/store.ts"
import { picco, PiccoError, run } from "@pwa/picco/picco.ts"
import { merge } from "./merging.ts"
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

const isChanged = ({ text, shared, tag, removed }: KeptText) => removed || (tag === "" ? text !== "" : text !== shared)

/** The time when it is written, to the second. They are in this order on Picco. */
const freeName = (app: string) => {
  const time = new Date()
  const part = (value: number) => `${value}`.padStart(2, "0")
  const day = [time.getFullYear(), time.getMonth() + 1, time.getDate()].map(part).join("")
  const start = `${day}-${[time.getHours(), time.getMinutes(), time.getSeconds()].map(part).join("")}`
  let name = `${start}.txt`
  for (let count = 2; kept.has(pathOf(app, name)); count++) name = `${start}-${count}.txt`
  return name
}

const create = async (app: string, text = "") => {
  const name = freeName(app)
  await keep({ path: pathOf(app, name), text, shared: "", tag: "", removed: false })
  return name
}

/** Both have this now. It can have been written on meanwhile. */
const share = async (path: string, text: string, tag: string) => {
  const now = kept.get(path)
  if (now) await keep({ ...now, shared: text, tag })
}

const send = async (app: string, note: KeptText) => {
  const { path, text, tag } = note
  await keep({ ...note, sent: text })
  await share(path, text, await run(picco.saveText(app, nameIn(path), tag, text)))
}

/** Takes what Picco has, together with what was changed here since. */
const take = async (app: string, name: string, tag: string) => {
  const text = await run(picco.text(app, name))
  const path = pathOf(app, name)
  const ours = kept.get(path)
  const theirs: KeptText = { path, text, shared: text, tag, removed: false }
  // Who has changed a text wants to have it, so it comes back if it was deleted here.
  if (!ours || ours.removed || !isChanged(ours)) return keep(theirs)
  // It is ours, and only its answer was lost.
  if (text === ours.sent) return keep({ ...ours, shared: text, tag })
  const both = merge(ours.shared, ours.text, text)
  if (both === undefined) await create(app, ours.text)
  await keep({ ...theirs, text: both ?? text })
}

const exchangeOne = async (app: string, name: string, tag: string | undefined) => {
  const ours = kept.get(pathOf(app, name))
  if (tag !== undefined && tag !== ours?.tag) await take(app, name, tag)
  const now = kept.get(pathOf(app, name))
  if (!now) return
  if (tag === undefined && now.tag !== "") {
    // It was deleted there. What was written here since then is a new text.
    if (now.removed || !isChanged(now)) return drop(now.path)
    await keep({ ...now, tag: "" })
    return send(app, { ...now, tag: "" })
  }
  if (!isChanged(now)) return
  if (!now.removed) return send(app, now)
  if (tag !== undefined) await run(picco.removeText(app, name, now.tag))
  await drop(now.path)
}

const ofApp = (app: string) => [...kept.values()].filter(({ path }) => path.startsWith(`${app}/`))

/** After this Picco gets all of them again. */
const forgetPicco = async (app: string) => {
  await loaded
  for (const text of ofApp(app)) await (text.removed ? drop(text.path) : keep({ ...text, shared: "", tag: "" }))
}

/** Fails if Picco leaves. What it has changed in between comes the next time. */
const exchange = (app: string) =>
  inTurn(async () => {
    await loaded
    const there = new Map((await run(picco.texts(app))).map(({ name, tag }) => [name, tag]))
    // An empty folder is that of a new card. Nobody deletes all of them there.
    if (there.size === 0) await forgetPicco(app)
    for (const name of new Set([...there.keys(), ...ofApp(app).map(({ path }) => nameIn(path))])) {
      await exchangeOne(app, name, there.get(name)).catch((error: unknown) => {
        if (!(error instanceof PiccoError && [404, 409].includes(error.status))) throw error
      })
    }
  })

const write = async (app: string, name: string, text: string) => {
  const now = kept.get(pathOf(app, name))
  if (now && now.text !== text) await keep({ ...now, text })
}

const remove = async (app: string, name: string) => {
  const now = kept.get(pathOf(app, name))
  if (now) await (now.tag === "" ? drop(now.path) : keep({ ...now, removed: true }))
}

/** What its list shows: the first line, and the next one that says something. */
const headOf = (text: string) => {
  const lines = text.split("\n").map((line) => line.replace(/^\s*(#+|- \[[ xX]\])\s*/, "").trim())
  const [title = "New Note", note] = lines.filter((line) => line !== "")
  return { title, note }
}

export const texts = {
  /** The newest first. */
  of: (app: string) =>
    [...shown().values()]
      .filter(({ path, removed }) => path.startsWith(`${app}/`) && !removed)
      .toSorted((one, other) => (one.path < other.path ? 1 : -1))
      .map(({ path, text }) => ({ name: nameIn(path), ...headOf(text) })),
  textOf: (app: string, name: string) => {
    const text = shown().get(pathOf(app, name))
    return text && !text.removed ? text.text : undefined
  },
  waiting: () => [...shown().values()].filter(isChanged).length,
  create,
  write,
  remove,
  exchange,
  forgetPicco
}
