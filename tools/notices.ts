/** The license file of a release: what the firmware is made of, and under which terms. */
import { Effect, FileSystem } from "effect"
import { cache, read, root } from "./project.ts"

const section = (title: string, body: string) => {
  const line = "=".repeat(72)
  return `\n${line}\n${title}\n${line}\n\n${body.trimEnd()}\n`
}

/** The licenses of the libraries inside the web server, from the packages that Cargo has built. */
const rustNotices = Effect.gen(function* () {
  const files = yield* FileSystem.FileSystem
  const metadata = JSON.parse(yield* read("cargo", ["metadata", "--format-version", "1", "--locked"])) as {
    readonly packages: ReadonlyArray<{ name: string; version: string; source: string | null; manifest_path: string }>
  }
  // The metadata also has what only the build needs.
  const tree = yield* read("cargo", ["tree", "--edges", "normal", "--prefix", "none", "--format", "{p}"])
  const inside = new Set(tree.split("\n").map((line) => line.split(" ")[0]))
  const libraries = metadata.packages.filter(({ name, source }) => source !== null && inside.has(name))
  const notices = yield* Effect.forEach(libraries, ({ name, version, manifest_path }) =>
    Effect.gen(function* () {
      const folder = manifest_path.slice(0, manifest_path.lastIndexOf("/"))
      const own = (yield* files.readDirectory(folder)).filter((file) =>
        /^(licen[cs]e|copying|unlicense|notice)/i.test(file)
      )
      const texts = yield* Effect.forEach(own, (file) => files.readFileString(`${folder}/${file}`))
      return section(`Rust: ${name} ${version}`, texts.join("\n\n"))
    })
  )
  // The standard library is inside too.
  const sysroot = yield* read("rustc", ["--print", "sysroot"])
  const std = yield* files.readFileString(`${sysroot}/share/doc/rust/COPYRIGHT-library.html`)
  const plain = std
    .replaceAll(/<[^>]+>/g, "")
    .replaceAll("&lt;", "<")
    .replaceAll("&gt;", ">")
    .replaceAll("&quot;", '"')
    .replaceAll("&#39;", "'")
    .replaceAll("&amp;", "&")
  return [...notices, section("Rust: the standard library", plain)]
})

/** Added to what CrossPoint's script has written about its own parts. */
export const addNotices = Effect.fn("addNotices")(function* (path: string) {
  const files = yield* FileSystem.FileSystem
  const parts = [
    yield* files.readFileString(path),
    section("Paperside MIT license", yield* files.readFileString(`${root}/LICENSE`)),
    section("The iPhone app", yield* files.readFileString(`${cache}/site/.vite/license.md`)),
    ...(yield* rustNotices)
  ]
  yield* files.writeFileString(path, parts.join(""))
})

/** Which sources a build is made from, for the first page of the file. */
export const revisions = Effect.gen(function* () {
  const files = yield* FileSystem.FileSystem
  const lock = JSON.parse(yield* files.readFileString(`${root}/flake.lock`)) as {
    readonly nodes: { readonly crosspoint: { readonly locked: { readonly rev: string } } }
  }
  return {
    PAPERSIDE_REVISION: yield* read("git", ["rev-parse", "HEAD"]),
    CROSSPOINT_REVISION: lock.nodes.crosspoint.locked.rev
  }
})
