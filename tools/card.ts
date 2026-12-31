/** The memory card of the emulated Picco. What is sent to it stays on it; delete the file for a new one. */
import { Effect, FileSystem } from "effect"
import { cache, root, run } from "./project.ts"

/** Free books of Project Gutenberg, by their number there. They are downloaded, not part of this repository. */
const library = {
  "Alice's Adventures in Wonderland - Lewis Carroll.epub": 11,
  "The Time Machine - H. G. Wells.epub": 35,
  "Classics/Frankenstein - Mary Shelley.epub": 84,
  "Classics/Pride and Prejudice - Jane Austen.epub": 1342,
  "Classics/The Adventures of Sherlock Holmes - Arthur Conan Doyle.epub": 1661,
  "Поэзия/Красавице, которая нюхала табак - Александр Пушкин.epub": 5316,
  "Поэзия/Духовные оды - Гавриил Державин.epub": 14741
}

const books = `${cache}/books`
export const card = `${cache}/card.img`

const download = Effect.fn("download")(function* (name: string, number: number) {
  const files = yield* FileSystem.FileSystem
  const path = `${books}/${name}`
  if (yield* files.exists(path)) return
  yield* Effect.log(`Downloading ${name}`)
  const book = yield* Effect.tryPromise(async () => {
    const reply = await fetch(`https://www.gutenberg.org/ebooks/${number}.epub3.images`)
    if (!reply.ok) throw new Error(`Project Gutenberg answered ${reply.status} for ${name}`)
    return new Uint8Array(await reply.arrayBuffer())
  })
  yield* files.makeDirectory(path.slice(0, path.lastIndexOf("/")), { recursive: true })
  yield* files.writeFile(path, book)
})

export const makeCard = Effect.gen(function* () {
  const files = yield* FileSystem.FileSystem
  if (yield* files.exists(card)) return
  yield* Effect.forEach(Object.entries(library), ([name, number]) => download(name, number), { concurrency: 2 })
  // The card gets its name once it is complete.
  const draft = `${card}.new`
  yield* files.remove(draft, { force: true })
  yield* run("eink-qemu", ["sd", "new", draft])
  const items = (yield* files.readDirectory(books)).map((name) => `${books}/${name}`)
  yield* run("eink-qemu", ["sd", "put", draft, ...items, `${root}/tools/card/.crosspoint`])
  yield* files.rename(draft, card)
})
