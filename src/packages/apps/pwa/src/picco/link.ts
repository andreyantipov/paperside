/**
 * The way to Picco: a data channel of WebRTC, and nobody in between. A browser wants an answer to its offer, which
 * usually comes over a server. Here the app writes that answer itself, since it knows everything that is in it.
 *
 * What goes over the channel is described in `src/cargo/link`.
 */
import { createSignal } from "solid-js"
import { type Pairing, pairing } from "./pairing.ts"

/** Of Picco. On a computer the tests take the one that the page has. */
const PORT = 41234
const isHere = location.hostname === "localhost"
/** In the network that Picco opens itself. */
const OWN = "192.168.4.1"

const PATIENCE = 10_000
/** Once it was asked to stop, it only has to finish what it is at. */
const FAREWELL = 3000
/** After this long in the background the way is gone, even if the browser does not know it yet. */
const NAP = 10_000
const PART = 16 * 1024
/** As far as a file may run ahead of what Picco has written. */
const AHEAD = 64 * 1024

const [isStranger, setStranger] = createSignal(pairing === undefined)
/** Picco does not let this app in. Only its code helps. */
export { isStranger }

/** What Safari looks for in the network: only a random number of version 4, so Picco has made its name look like one. */
const nameOf = (print: Uint8Array) => {
  const bytes = print.slice(0, 16)
  bytes[6] = (bytes[6]! & 0x0f) | 0x40
  bytes[8] = (bytes[8]! & 0x3f) | 0x80
  const hex = [...bytes].map((byte) => byte.toString(16).padStart(2, "0")).join("")
  return `${[hex.slice(0, 8), hex.slice(8, 12), hex.slice(12, 16), hex.slice(16, 20), hex.slice(20)].join("-")}.local`
}

/** What Picco would answer to the offer. */
const answerOf = (offer: string, print: Uint8Array): RTCSessionDescriptionInit => {
  // Picco reads this in the first packet, so both sides know it without having talked before.
  const secret = `paperside/${/a=ice-pwd:(\S+)/.exec(offer)?.[1]}`
  const hex = [...print].map((byte) => byte.toString(16).padStart(2, "0")).join(":")
  const hosts = isHere ? ["127.0.0.1"] : [nameOf(print), OWN]
  const port = isHere ? location.port : PORT
  return {
    type: "answer",
    sdp: [
      "v=0",
      "o=- 1 1 IN IP4 0.0.0.0",
      "s=-",
      "t=0 0",
      "a=ice-lite",
      "a=group:BUNDLE 0",
      "m=application 9 UDP/DTLS/SCTP webrtc-datachannel",
      "c=IN IP4 0.0.0.0",
      "a=mid:0",
      `a=ice-ufrag:${secret}`,
      `a=ice-pwd:${secret}`,
      `a=fingerprint:sha-256 ${hex.toUpperCase()}`,
      "a=setup:passive",
      "a=sctp-port:5000",
      `a=max-message-size:${4 * PART}`,
      ...hosts.map((host, at) => `a=candidate:${at + 1} 1 udp ${2_130_706_431 - at} ${host} ${port} typ host`),
      "a=end-of-candidates",
      ""
    ].join("\r\n")
  }
}

type Way = {
  readonly channel: RTCDataChannel
  /** Who listens right now. */
  hear: (message: string | Uint8Array<ArrayBuffer>) => void
  lost: () => void
  readonly leave: () => void
}

const connect = async ({ print, code, key }: Pairing) => {
  const peer = new RTCPeerConnection()
  const channel = peer.createDataChannel("paperside", { negotiated: true, id: 0 })
  channel.binaryType = "arraybuffer"
  const way: Way = {
    channel,
    hear: () => {},
    lost: () => {},
    leave: () => {
      if (current === way) current = coming = undefined
      peer.close()
      way.lost()
    }
  }
  channel.addEventListener("message", ({ data }) => way.hear(typeof data === "string" ? data : new Uint8Array(data)))
  channel.addEventListener("close", way.leave)
  peer.addEventListener("connectionstatechange", () => void (peer.connectionState === "failed" && way.leave()))
  const greeting = new Promise<void>((resolve, reject) => {
    way.lost = () => reject(new Error("Picco does not answer."))
    way.hear = (word) => {
      setStranger(word === "stranger")
      if (word === "welcome") resolve()
      else way.leave()
    }
  })
  const silence = setTimeout(way.leave, PATIENCE)
  channel.addEventListener("open", () => channel.send(`hello ${code} ${key}`))
  try {
    const offer = await peer.createOffer()
    await peer.setLocalDescription(offer)
    await peer.setRemoteDescription(answerOf(offer.sdp ?? "", print))
    await greeting
    return way
  } catch (error) {
    way.leave()
    throw error
  } finally {
    clearTimeout(silence)
  }
}

let coming: Promise<Way> | undefined
let current: Way | undefined
/** One question after the other has the channel for itself. */
let last: Promise<unknown> = Promise.resolve()

const reach = () => {
  if (!pairing) return Promise.reject(new Error("The app does not know a Picco yet."))
  coming ??= connect(pairing).then(
    (way) => (current = way),
    (error: unknown) => {
      coming = undefined
      throw error
    }
  )
  return coming
}

let hiddenAt = 0
document.addEventListener("visibilitychange", () => {
  if (document.hidden) hiddenAt = Date.now()
  else if (Date.now() - hiddenAt > NAP) current?.leave()
})
// Otherwise Picco would wait for it for a while.
window.addEventListener("pagehide", () => current?.leave())

export type Question = {
  readonly method: string
  readonly url: string
  readonly body?: Blob | undefined
  readonly signal?: AbortSignal | undefined
  /** How many bytes of the body Picco has. */
  readonly onSent?: (bytes: number) => void
}

const HEAD_END = [13, 10, 13, 10]
const endOfHead = (bytes: Uint8Array) => bytes.findIndex((_, at) => HEAD_END.every((byte, i) => bytes[at + i] === byte))

/** Resolves with the answer as soon as it begins. `over` is when the channel is free again. */
const exchange = (way: Way, { method, url, body, signal, onSent }: Question, over: () => void) =>
  new Promise<Response>((resolve, reject) => {
    const { channel } = way
    const size = body?.size ?? 0
    const head = new TextEncoder().encode(`${method} ${url} HTTP/1.1\r\nContent-Length: ${size}\r\n\r\n`)
    let taken = 0
    let goOn = () => {}
    let isOver = false
    let farewell: ReturnType<typeof setTimeout> | undefined
    let start = new Uint8Array()
    let rest: ReadableStreamDefaultController<Uint8Array> | undefined
    const finish = (error?: Error) => {
      if (isOver) return
      isOver = true
      clearTimeout(farewell)
      signal?.removeEventListener("abort", stop)
      way.hear = way.lost = () => {}
      goOn()
      if (error) {
        reject(error)
        rest?.error(error)
      } else rest?.close()
      over()
    }
    const stop = () => {
      if (isOver || farewell !== undefined) return
      farewell = setTimeout(way.leave, FAREWELL)
      if (channel.readyState === "open") channel.send("stop")
      const error = new DOMException("It was stopped.", "AbortError")
      reject(error)
      rest?.error(error)
      rest = undefined
      goOn()
    }
    const begin = () => {
      const end = endOfHead(start)
      if (end < 0) return
      const status = Number(new TextDecoder().decode(start.subarray(0, end)).split(" ")[1])
      const stream = new ReadableStream<Uint8Array>({ start: (controller) => void (rest = controller), cancel: stop })
      const early = start.slice(end + HEAD_END.length)
      if (early.length > 0) rest?.enqueue(early)
      resolve(new Response(stream, { status }))
    }
    way.lost = () => finish(new Error("The connection was lost."))
    way.hear = (message) => {
      if (message === "end") return finish(rest || farewell ? undefined : new Error("The answer is empty."))
      if (message === "lost") return finish(new Error("The answer is not complete."))
      if (typeof message === "string") {
        taken = Number(/^took (\d+)$/.exec(message)?.[1] ?? taken)
        onSent?.(Math.max(0, taken - head.length))
        return goOn()
      }
      if (farewell !== undefined) return
      if (rest) return rest.enqueue(message)
      start = new Uint8Array([...start, ...message])
      begin()
    }
    const send = async () => {
      channel.send("ask")
      channel.send(head)
      // It may answer before it has all of it.
      for (let at = 0; body && at < size && !isOver && farewell === undefined; at += PART) {
        const part = await body.slice(at, at + PART).arrayBuffer()
        while (head.length + at - taken > AHEAD && !isOver && farewell === undefined)
          await new Promise<void>((resolve) => void (goOn = resolve))
        if (!isOver && farewell === undefined) channel.send(part)
      }
    }
    signal?.addEventListener("abort", stop)
    send().catch((error: unknown) => finish(error instanceof Error ? error : new Error(String(error))))
  })

/** Asks Picco something, after everything that was asked before. */
export const ask = async (question: Question): Promise<Response> => {
  const before = last
  let over = () => {}
  last = new Promise<void>((resolve) => (over = resolve))
  let way: Way
  try {
    way = await before.then(reach)
    // Nobody waits for it any more.
    question.signal?.throwIfAborted()
  } catch (error) {
    over()
    throw error
  }
  return exchange(way, question, over)
}

/** The same for what expects a browser's own `fetch`. */
export const fetchFromPicco: typeof fetch = async (input, init) => {
  const { pathname, search } = new URL(input instanceof Request ? input.url : input, location.href)
  return ask({
    method: init?.method ?? "GET",
    url: `${pathname}${search}`,
    body: init?.body ? new Blob([init.body as BlobPart]) : undefined,
    signal: init?.signal ?? undefined
  })
}
