/**
 * The settings of Picco as the iPhone knows them. A change shows at once and goes to Picco when it is near, so nobody
 * has to wait for it. If a setting was changed on both, that of the iPhone counts.
 */
import { Schema } from "effect"
import { createSignal } from "solid-js"
import { messageOf } from "@paperside/ui"
import { picco, PiccoError, run } from "@pwa/picco/picco.ts"
import { away } from "@pwa/picco/presence.ts"
import { recall } from "@pwa/recall.ts"
import { inTurn } from "./turns.ts"
import { Known, type Catalog, type Network, type Setting } from "@pwa/picco/schema.ts"

type NewNetwork = { readonly ssid: string; readonly password: string }
type NewCatalog = Record<"name" | "url" | "username" | "password", string>
type Change =
  | { readonly kind: "set"; readonly key: string; readonly value: number | string }
  | { readonly kind: "addNetwork"; readonly network: NewNetwork }
  | { readonly kind: "removeNetwork"; readonly ssid: string }
  | { readonly kind: "addCatalog"; readonly catalog: NewCatalog }
  | { readonly kind: "removeCatalog"; readonly name: string; readonly url: string }

const KNOWN = "known"
const CHANGES = "changes"

const [known, setKnown] = createSignal(recall(KNOWN, Schema.decodeUnknownSync(Schema.fromJsonString(Known))))
/** In the order in which they were made. The signal is only for what shows them. */
let changes = recall<ReadonlyArray<Change>>(CHANGES, JSON.parse) ?? []
const [shown, setShown] = createSignal(changes)
/** Why Picco did not take a value, by the key of its setting. */
const [refused, setRefused] = createSignal<Readonly<Record<string, string | undefined>>>({})

const keep = (next: ReadonlyArray<Change>) => {
  changes = next
  setShown(next)
  localStorage.setItem(CHANGES, JSON.stringify(next))
}

const isSame = (one: { name: string; url: string }, other: { name: string; url: string }) =>
  one.url === other.url && one.name === other.name

const apply = async (change: Change) => {
  switch (change.kind) {
    case "set":
      return run(picco.changeSetting(change.key, change.value))
    case "addNetwork":
      return run(picco.addNetwork(change.network))
    case "removeNetwork": {
      const network = (await run(picco.networks)).find(({ ssid }) => ssid === change.ssid)
      return network && run(picco.removeNetwork(network.index))
    }
    case "addCatalog": {
      // The answer to an earlier try can be lost.
      const isThere = (await run(picco.catalogs)).some((catalog) => isSame(catalog, change.catalog))
      return isThere || run(picco.addCatalog(change.catalog))
    }
    case "removeCatalog": {
      const catalog = (await run(picco.catalogs)).find((one) => isSame(one, change))
      return catalog && run(picco.removeCatalog(catalog.index))
    }
  }
}

/** Sends the changes and asks for everything anew. Fails if Picco leaves, and then the rest waits. */
const exchange = async () => {
  for (let change = changes[0]; change; change = changes[0]) {
    const current = change
    try {
      await apply(current)
      if (current.kind === "set") setRefused((others) => ({ ...others, [current.key]: undefined }))
    } catch (error) {
      if (error instanceof PiccoError && error.passes) throw error
      if (current.kind === "set") setRefused((others) => ({ ...others, [current.key]: messageOf(error) }))
      else problems.set(current, error)
    }
    keep(changes.filter((one) => one !== current))
  }
  const [status, settings, networks, catalogs] = [
    await run(picco.status),
    await run(picco.settings),
    await run(picco.networks),
    await run(picco.catalogs)
  ]
  const next = { status, settings, networks, catalogs }
  localStorage.setItem(KNOWN, JSON.stringify(next))
  setKnown(next)
}

/** What it says of itself is newer than the rest. */
const note = (status: Known["status"]) => {
  const all = known()
  if (all) setKnown({ ...all, status })
}

const problems = new WeakMap<Change, unknown>()
const exchangeInTurn = () => inTurn(exchange)

const make = async (change: Change, replaces: (other: Change) => boolean = () => false) => {
  keep([...changes.filter((other) => !replaces(other)), change])
  if (away()) return
  // If Picco leaves meanwhile, the change waits for it.
  await exchangeInTurn().catch(() => {})
  if (problems.has(change)) throw problems.get(change)
}

const valueOf = (setting: Setting): Setting => {
  const change = shown().findLast((one) => one.kind === "set" && one.key === setting.key)
  return change?.kind === "set" ? ({ ...setting, value: change.value } as Setting) : setting
}

const networks = () => {
  let all: ReadonlyArray<Pick<Network, "ssid">> = known()?.networks ?? []
  for (const change of shown()) {
    if (change.kind === "addNetwork") {
      const { ssid } = change.network
      all = all.filter((one) => one.ssid !== ssid).concat({ ssid })
    } else if (change.kind === "removeNetwork") all = all.filter((one) => one.ssid !== change.ssid)
  }
  return all
}

const catalogs = () => {
  let all: ReadonlyArray<Pick<Catalog, "name" | "url">> = known()?.catalogs ?? []
  for (const change of shown()) {
    if (change.kind === "addCatalog") all = all.concat(change.catalog)
    else if (change.kind === "removeCatalog") all = all.filter((one) => !isSame(one, change))
  }
  return all
}

export const reader = {
  known: () => known() !== undefined,
  status: () => known()?.status,
  waiting: () => shown().length,
  exchange: exchangeInTurn,
  note,

  settings: () => (known()?.settings ?? []).map(valueOf),
  refused: (key: string) => refused()[key],
  set: (key: string, value: number | string) =>
    make({ kind: "set", key, value }, (other) => other.kind === "set" && other.key === key),

  networks,
  addNetwork: (network: NewNetwork) => make({ kind: "addNetwork", network }),
  removeNetwork: (ssid: string) =>
    make({ kind: "removeNetwork", ssid }, (other) => other.kind === "addNetwork" && other.network.ssid === ssid),

  catalogs,
  addCatalog: (catalog: NewCatalog) => make({ kind: "addCatalog", catalog }),
  removeCatalog: ({ name, url }: { name: string; url: string }) =>
    make(
      { kind: "removeCatalog", name, url },
      (other) => other.kind === "addCatalog" && isSame(other.catalog, { name, url })
    )
}
