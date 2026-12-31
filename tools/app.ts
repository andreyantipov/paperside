/** Builds the iPhone app into the files that the server carries. */
import { createHash } from "node:crypto"
import { gzipSync } from "node:zlib"
import { Effect, FileSystem } from "effect"
import { testCompanion } from "./companion.ts"
import { testGrid } from "./grid.ts"
import { cache, root, run } from "./project.ts"

const pwa = `${root}/src/packages/apps/pwa`
const ui = `${root}/src/packages/libs/ui`
const bundle = `${cache}/app`

export const buildApp = Effect.gen(function* () {
  const files = yield* FileSystem.FileSystem
  const site = `${cache}/site`
  yield* run("pnpm", ["run", "build", "--outDir", site, "--emptyOutDir", "--logLevel", "warn"], { cwd: pwa })
  // The iPhone keeps the app. With versions in the page, a new page never runs with old parts.
  let page = yield* files.readFileString(`${site}/index.html`)
  for (const name of ["app.css", "app.js"]) {
    const version = createHash("sha256")
      .update(yield* files.readFile(`${site}/${name}`))
      .digest("hex")
      .slice(0, 12)
    page = page.replace(`"/${name}"`, `"/${name}?v=${version}"`)
  }
  yield* files.writeFileString(`${site}/index.html`, page)
  yield* files.makeDirectory(bundle, { recursive: true })
  let total = 0
  for (const name of ["index.html", "app.css", "app.js", "manifest.webmanifest"]) {
    const small = gzipSync(yield* files.readFile(`${site}/${name}`), { level: 9 })
    total += small.length
    yield* files.writeFile(`${bundle}/${name}.gz`, small)
  }
  yield* files.copyFile(`${site}/icon.png`, `${bundle}/icon.png`)
  yield* Effect.log(`App: ${Math.ceil(total / 1024)} KB compressed`)
})

/** The app on this computer, updated as it is edited. */
export const runApp = run("pnpm", ["run", "dev"], { cwd: pwa })

/** The rules of TypeScript and Rust, and those of this project in .linter. */
export const lint = Effect.gen(function* () {
  yield* run("oxfmt", ["--check"])
  yield* run("oxlint", [])
  yield* run("ast-grep", ["scan", "--config", ".linter/sgconfig.yml"])
  yield* run("ast-grep", ["test", "--config", ".linter/sgconfig.yml", "--skip-snapshot-tests"])
  yield* run("node", ["--test", ".linter/structure.test.ts"])
  yield* run("cargo", ["fmt", "--check"])
  // Clippy builds the web server, which carries the app.
  yield* buildApp
  yield* run("cargo", ["clippy", "--quiet", "--all-targets", "--", "--deny", "warnings"])
})

/** Changes what can be changed without a person. */
export const fix = Effect.gen(function* () {
  yield* run("oxlint", ["--fix"])
  yield* run("oxfmt", [])
  yield* run("cargo", ["fmt"])
})

export const testOurs = Effect.gen(function* () {
  yield* run("tsc", ["--noEmit"])
  yield* buildApp
  yield* Effect.all([run("pnpm", ["run", "check"], { cwd: ui }), run("pnpm", ["run", "check"], { cwd: pwa })], {
    concurrency: 2
  })
  yield* run("cargo", ["test", "--quiet"])
  yield* testGrid
  yield* testCompanion
})
