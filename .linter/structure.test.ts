/** What ast-grep cannot see: where files are and what they are called. */
import assert from "node:assert/strict"
import { execFileSync } from "node:child_process"
import { readFileSync, statSync } from "node:fs"
import { basename, dirname, resolve } from "node:path"
import { test } from "node:test"

const root = resolve(import.meta.dirname, "..")
const files = execFileSync("git", ["ls-files", "--cached", "--others", "--exclude-standard"], { cwd: root })
  .toString()
  .trim()
  .split("\n")
  // Git still lists a file that was just deleted.
  .filter((file) => (statSync(`${root}/${file}`, { throwIfNoEntry: false })?.size ?? 0) > 0)
const under = (folder: string) => files.filter((file) => file.startsWith(`${folder}/`))
const text = (file: string) => readFileSync(`${root}/${file}`, "utf8")

const ui = "src/packages/libs/ui"
const groups = new Set(["actions", "input", "layout", "navigation", "presentation", "status"])
const parts = under(ui).filter((file) => groups.has(file.slice(ui.length + 1).split("/")[0]!))

for (const folder of new Set(parts.map(dirname))) {
  test(`${folder} is one component, named as its folder`, () => {
    const name = basename(folder)
    assert.match(name, /^[A-Z][A-Za-z]+$/)
    const own = new Set([`${name}.tsx`, `${name}.style.ts`, `${name}.primitive.ts`])
    const found = parts.filter((file) => dirname(file) === folder).map((file) => basename(file))
    assert.ok(found.includes(`${name}.tsx`))
    assert.deepEqual(
      found.filter((file) => !own.has(file)),
      []
    )
    assert.ok(text(`${ui}/index.ts`).includes(`"./${folder.slice(ui.length + 1)}/${name}.tsx"`))
  })
}

test("a helper of the ui library is in the component or the theme that it belongs to", () => {
  const known = new Set(["index.ts", "panda.config.ts", "vite.config.ts"])
  const loose = under(ui)
    .map((file) => file.slice(ui.length + 1))
    .filter((file) => /^[^/]+\.tsx?$/.test(file))
  assert.deepEqual(
    loose.filter((file) => !known.has(file)),
    []
  )
})

test("a file with a component is named as one", () => {
  const app = under("src/packages/apps").filter((file) => file.endsWith(".tsx") && basename(file) !== "main.tsx")
  assert.deepEqual(
    app.filter((file) => !/^[A-Z][A-Za-z]+\.tsx$/.test(basename(file))),
    []
  )
})

test("code is where it is built: crates in src/cargo, apps and libraries in src/packages", () => {
  const known = /^src\/(cargo\/(launcher|os|runtime|sdk|ui|webserver|apps\/[a-z-]+)|packages\/(apps|libs)\/[a-z-]+)\//
  assert.deepEqual(
    under("src").filter((file) => !known.test(file)),
    []
  )
})

/** What each layer stands on. CrossPoint is below `os`, which is the only one that knows it and is known by none. */
const LAYERS: Readonly<Record<string, ReadonlyArray<string>>> = {
  ui: [],
  sdk: ["paperside-ui"],
  launcher: ["paperside-ui"],
  runtime: ["paperside-sdk", "paperside-ui"],
  webserver: []
}

test("a layer of the reader knows only those below it: CrossPoint, the system, the SDK, the apps", () => {
  const own = /^(launcher|paperside-[a-z]+|[a-z]+-app)\b/
  // What their tests need is another matter.
  const needs = (file: string) =>
    (text(file).split("\n[dependencies]\n")[1]?.split(/^\[/m)[0] ?? "")
      .split("\n")
      .flatMap((line) => own.exec(line)?.[0] ?? [])
  const crates = files.filter((file) => /^src\/cargo\/.+\/Cargo\.toml$/.test(file) && !file.startsWith("src/cargo/os/"))
  assert.ok(crates.length >= 8)
  for (const file of crates) {
    const crate = dirname(file).slice("src/cargo/".length)
    const allowed = crate.startsWith("apps/") ? ["paperside-ui"] : LAYERS[crate]
    assert.ok(allowed, `${crate} is in no layer`)
    assert.deepEqual(
      needs(file).filter((name) => !allowed.includes(name)),
      [],
      `${crate} knows too much`
    )
  }
})

test("an app that comes with the reader says what it is, as any other app does", () => {
  const apps = new Set(under("src/cargo/apps").map((file) => file.split("/").slice(0, 4).join("/")))
  for (const app of apps) {
    assert.ok(files.includes(`${app}/icon.txt`), `${app} has no icon`)
    const about = JSON.parse(text(`${app}/app.json`))
    assert.deepEqual(Object.keys(about), ["id", "name", "summary"])
    assert.equal(about.id, basename(app))
  }
})

test("no more screens of CrossPoint are opened than those that are left", () => {
  // Each one that gets its own screen is taken off this list. None is added.
  const left = ["KeyboardEntry", "WifiSelection", "BleSettings", "ClockSettings", "OtaUpdate", "TextSettings"]
  const opened = under("src/cargo/os/bridge").flatMap((file) =>
    [...text(file).matchAll(/"activities\/(?:network|settings|util|home)\/(\w+)Activity\.h"/g)].map(([, name]) => name!)
  )
  assert.deepEqual(new Set(opened), new Set(left))
})

test("the bridge has the folders and names of CrossPoint", () => {
  const known = /^src\/cargo\/os\/bridge\/(components|home|network|reader|util)\/[A-Z][A-Za-z]+\.(cpp|h)$/
  assert.deepEqual(
    under("src/cargo/os/bridge").filter((file) => !known.test(file)),
    []
  )
})

test("the repository is in English", () => {
  // The titles of the free books on the emulated card are data.
  const written = files.filter((file) => /\.(ts|tsx|css|html|json|rs|cpp|h|md|yml|toml|nix|patch)$/.test(file))
  assert.deepEqual(
    written.filter((file) => file !== "tools/card.ts" && /\p{Script=Cyrillic}/u.test(text(file))),
    []
  )
})
