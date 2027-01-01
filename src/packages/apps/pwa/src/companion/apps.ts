/**
 * The apps of Picco. What is chosen here is kept on the iPhone until Picco is near, and then goes there by itself; nobody
 * needs the internet and Picco at the same time.
 */
import { Schema } from "effect"
import { createSignal } from "solid-js"
import { messageOf } from "@paperside/ui"
import { iphone } from "@pwa/iphone/store.ts"
import { isNewer } from "@pwa/picco/firmware.ts"
import { picco, PiccoError, run } from "@pwa/picco/picco.ts"
import { away } from "@pwa/picco/presence.ts"
import { available, downloadApp, offerOf } from "@pwa/picco/registry.ts"
import { Installed } from "@pwa/picco/schema.ts"
import { recall } from "@pwa/recall.ts"
import { texts } from "./texts.ts"
import { inTurn } from "./turns.ts"
import { fingerprint } from "./uploads.ts"

const INSTALLED = "apps"
const REMOVING = "removingApps"
const ORIGINS = "originsOfApps"

const [installed, setInstalled] = createSignal(
  recall(INSTALLED, Schema.decodeUnknownSync(Schema.fromJsonString(Schema.Array(Installed)))) ?? []
)
const [removing, setRemoving] = createSignal(recall<ReadonlyArray<string>>(REMOVING, JSON.parse) ?? [])
/** The ids of those that wait for Picco. */
const [waiting, setWaiting] = createSignal<ReadonlyArray<string>>([])
/** How much of an app has come, from 0 to 1, and why one did not. */
const [progress, setProgress] = createSignal<Readonly<Record<string, number | undefined>>>({})
const [problems, setProblems] = createSignal<Readonly<Record<string, string | undefined>>>({})

/** The registry of each app, by its id. */
const [origins, setOrigins] = createSignal(recall<Readonly<Record<string, string>>>(ORIGINS, JSON.parse) ?? {})
let from = origins()
const keepOrigins = (next: Readonly<Record<string, string>>) => {
  from = next
  localStorage.setItem(ORIGINS, JSON.stringify(next))
  setOrigins(next)
}

/** The signals say it after the next flush, so what counts is kept here. */
let leaving = removing()
const keepRemoving = (ids: ReadonlyArray<string>) => {
  leaving = ids
  localStorage.setItem(REMOVING, JSON.stringify(ids))
  setRemoving(ids)
}
let there = installed()
const learn = (apps: ReadonlyArray<Installed>) => {
  there = apps
  localStorage.setItem(INSTALLED, JSON.stringify(apps))
  setInstalled(apps)
}

const lookWhatWaits = async () => setWaiting((await iphone.apps()).map(({ path }) => path))
void lookWhatWaits().catch(() => {})

const tell = (id: string, problem?: string) => setProblems((all) => ({ ...all, [id]: problem }))

/** A refusal is told at the app, and it does not come again. Otherwise it waits. */
const install = async (id: string, file: Blob) => {
  try {
    const upload = await fingerprint(id, file)
    await run(picco.upload({ file, id: upload, isApp: true }))
    // A lost answer shows in the list, which is asked for next.
    await run(picco.installApp(upload))
  } catch (error) {
    if (!(error instanceof PiccoError) || error.passes) throw error
    if (error.status !== 404) tell(id, messageOf(error))
  }
  // It was removed or lost there, so nothing is missing because somebody has deleted it.
  if (!there.some((app) => app.id === id)) await texts.forgetPicco(id)
  await iphone.dropApp(id)
}

/** Does what waits, and learns what is there. Fails if Picco leaves. */
const exchange = () =>
  inTurn(async () => {
    for (const id of leaving) {
      await run(picco.removeApp(id)).catch((error: unknown) => {
        if (error instanceof PiccoError && error.passes) throw error
      })
      keepRemoving(leaving.filter((other) => other !== id))
    }
    learn(await run(picco.apps))
    for (const { path, file } of await iphone.apps()) {
      await install(path, file)
      learn(await run(picco.apps))
      await lookWhatWaits()
    }
  })

const get = async (id: string) => {
  const app = offerOf(id, from[id])
  if (!app || progress()[id] !== undefined) return
  const tellProgress = (part: number | undefined) => setProgress((all) => ({ ...all, [id]: part }))
  tell(id)
  tellProgress(0)
  try {
    const file = await downloadApp(app, tellProgress)
    await iphone.keepApp({ path: id, version: app.version, file })
    keepOrigins({ ...from, [id]: app.source })
    keepRemoving(leaving.filter((other) => other !== id))
    await lookWhatWaits()
    if (!away()) void exchange().catch(() => {})
  } catch (error) {
    tell(id, messageOf(error))
  } finally {
    tellProgress(undefined)
  }
}

const remove = async (id: string) => {
  const { [id]: _, ...others } = from
  keepOrigins(others)
  await iphone.dropApp(id)
  await lookWhatWaits()
  keepRemoving([...leaving.filter((other) => other !== id), id])
  if (!away()) void exchange().catch(() => {})
}

const all = () => installed().filter(({ id }) => !removing().includes(id))
const newer = (id: string) => {
  const [ours, theirs] = [all().find((app) => app.id === id), offerOf(id, origins()[id])]
  return ours && theirs && isNewer(theirs.version, ours.version) ? theirs : undefined
}

export const apps = {
  installed: all,
  /** Those that Picco does not have. */
  more: () => available()?.filter(({ id }) => !all().some((app) => app.id === id)),
  newer,
  hasUpdates: () => all().some(({ id }) => newer(id) !== undefined && !waiting().includes(id)),
  isWaiting: (id: string) => waiting().includes(id),
  waiting: () => waiting().length + removing().length,
  progress: (id: string) => progress()[id],
  problem: (id: string) => problems()[id],
  get,
  remove,
  exchange
}
