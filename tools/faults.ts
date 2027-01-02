/**
 * Breaks the link between the app and Picco, as it happens to people who walk around. What goes over it is encrypted, so
 * this stands inside the page, between the app and the browser.
 */
/// <reference lib="dom" />
import type { Page } from "playwright-core"

/** `nothing` is a question that never arrives, and `stops` an answer without its second half: both are only silence. */
export type Fault = {
  /** A pattern for the first line of a question, as in `GET /api/status`. */
  readonly ask: string
  readonly does:
    | "nothing"
    | "stops"
    /** Picco has no time. */
    | "refuses"
    /** The connection ends before the question arrives. */
    | "breaks"
    /** It ends before the answer arrives. */
    | "loses"
    /** And from then on Picco is away. */
    | "leaves"
  readonly times?: number
}

const inPage = () => {
  // A test replaces them.
  const kept = { get: localStorage.getItem.bind(localStorage), set: localStorage.setItem.bind(localStorage) }
  const read = <T>(key: string, other: T): T => JSON.parse(kept.get(key) ?? "null") ?? other
  const write = (key: string, value: unknown) => kept.set(key, JSON.stringify(value))
  const AWAY: Fault = { ask: "", does: "nothing" }
  const takes = (line: string) => {
    const faults = read<ReadonlyArray<Fault>>("faults", [])
    const fault = faults.find(({ ask, times }) => times !== 0 && new RegExp(ask).test(line))
    if (fault?.times)
      write(
        "faults",
        faults.map((one) => (one === fault ? { ...one, times: fault.times! - 1 } : one))
      )
    return fault?.does
  }
  const now = new WeakMap<RTCDataChannel, { does: Fault["does"] | undefined; hear: (data: unknown) => void }>()
  const send: (data: string) => void = RTCDataChannel.prototype.send
  const { addEventListener } = RTCDataChannel.prototype
  RTCDataChannel.prototype.addEventListener = function (this: RTCDataChannel, type: string, listener: never) {
    if (type !== "message") return addEventListener.call(this, type, listener)
    const hear = (data: unknown) => (listener as (event: unknown) => void)({ data })
    now.set(this, { does: undefined, hear })
    addEventListener.call(this, type, (event) => {
      const { data } = event as MessageEvent<string | ArrayBuffer>
      const state = now.get(this)!
      const isAnswer = typeof data !== "string"
      if (state.does === "nothing" || state.does === "refuses") return
      if (isAnswer && (state.does === "loses" || state.does === "leaves")) {
        if (state.does === "leaves") write("faults", [AWAY])
        state.does = "nothing"
        return this.close()
      }
      if (isAnswer && state.does === "stops") {
        state.does = "nothing"
        return hear(data.slice(0, data.byteLength / 2))
      }
      hear(data)
    })
  }
  RTCDataChannel.prototype.send = function (this: RTCDataChannel, data: never) {
    const state = now.get(this)
    const pass = () => send.call(this, data)
    if (!state) return pass()
    const given: unknown = data
    const text = given instanceof Uint8Array ? new TextDecoder().decode(given) : given
    const line = typeof text === "string" && / HTTP\/1\.1\r\n/.test(text) ? text.split(" HTTP/1.1")[0]! : undefined
    const isLost = () => state.does === "nothing" || state.does === "refuses"
    if (line === undefined) {
      // It waits for what it is about.
      if (text === "ask") return
      if (typeof text === "string" && text.startsWith("hello")) state.does = takes(text)
      // Nor does what belongs to a question that has not arrived.
      return isLost() ? undefined : pass()
    }
    write("asked", [...read<ReadonlyArray<string>>("asked", []), line])
    state.does = takes(line)
    if (state.does === "breaks") return this.close()
    if (!isLost()) {
      send.call(this, "ask")
      return pass()
    }
    if (state.does === "nothing") return
    setTimeout(() => {
      state.hear(new TextEncoder().encode('HTTP/1.1 503\r\n\r\n{"error":"Picco is busy"}').buffer)
      state.hear("end")
    })
  }
}

/** Comes before the first page. */
export const breakLink = (page: Page) => page.addInitScript(inPage)

/** From now on, and only this. Needs a page of the app, or of its site. */
export const goWrong = (page: Page, faults: ReadonlyArray<Fault>) =>
  page.evaluate((text) => {
    localStorage.setItem("faults", text)
    localStorage.setItem("asked", "[]")
  }, JSON.stringify(faults))

/** The questions since then. */
export const asked = (page: Page) =>
  page.evaluate((): ReadonlyArray<string> => JSON.parse(localStorage.getItem("asked") ?? "[]"))
export const isGone = (page: Page) => page.evaluate(() => localStorage.getItem("faults")?.includes('"ask":""') ?? false)
