/**
 * Books on their way to the iPhone. They come in pieces, and each stays here: a book goes on where it was cut, also
 * after the app was closed, and other questions to Picco do not have to wait until all of it is there.
 */
import { createSignal } from "solid-js"
import { iphone } from "@pwa/iphone/store.ts"
import { picco, run } from "@pwa/picco/picco.ts"
import { inTurn } from "./turns.ts"

const PIECE = 256 * 1024

const [parts, setParts] = createSignal<ReadonlyMap<string, number>>(new Map())
/** How much of a book is here, from 0 to 1, while it comes. */
export const partOf = (path: string) => parts().get(path)
export const isArriving = () => parts().size > 0

/** The book that comes now, out of several, in bytes: all of them, and those before it. */
type Turn = { readonly path: string; readonly size: number; readonly before: number; readonly all: number }
const [turn, setTurn] = createSignal<Turn>()
/** How much of all the books is here, from 0 to 1, while they come one after another. */
export const partOfAll = () => {
  const now = turn()
  const part = now && partOf(now.path)
  return part === undefined ? undefined : (now!.before + now!.size * part) / now!.all
}
export { setTurn }

const note = (path: string, part: number | undefined) =>
  void setParts((all) => {
    const next = new Map(all)
    if (part === undefined) next.delete(path)
    else next.set(path, part)
    return next
  })

const running = new Map<string, Promise<Blob>>()

const fetchBook = async (path: string, size: number) => {
  const pieces: Array<ArrayBuffer> = [...(await iphone.pieces(path, size).catch(() => []))]
  let here = pieces.reduce((sum, { byteLength }) => sum + byteLength, 0)
  note(path, here / size)
  while (here < size) {
    const from = here
    const bytes = await inTurn(() => run(picco.piece(path, from, PIECE)))
    if (bytes.byteLength === 0) throw new Error("The book has changed on Picco. Try again.")
    const piece = new Uint8Array(bytes).buffer
    pieces.push(piece)
    // Without room for it on the iPhone the book still comes, as long as the app is open.
    await iphone.keepPiece(path, size, from, piece).catch(() => {})
    here += piece.byteLength
    note(path, here / size)
  }
  return new Blob(pieces)
}

/** The whole book. Whoever asks for the same one meanwhile gets it too. */
export const download = (path: string, size: number) => {
  const name = `${path}/${size}`
  const found =
    running.get(name) ??
    fetchBook(path, size).finally(() => {
      running.delete(name)
      note(path, undefined)
    })
  running.set(name, found)
  return found
}
