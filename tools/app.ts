/** Builds the iPhone app into the files that the server carries. */
import { Effect, FileSystem } from "effect"
import { testGrid } from "./grid.ts"
import { cache, root, run } from "./project.ts"

const pwa = `${root}/src/packages/apps/pwa`
const ui = `${root}/src/packages/libs/ui`
const bundle = `${cache}/app`

export const buildApp = Effect.gen(function*() {
  const files = yield* FileSystem.FileSystem
  const site = `${cache}/site`
  yield* run("bun", ["run", "build", "--outDir", site, "--emptyOutDir", "--logLevel", "warn"], { cwd: pwa })
  yield* files.makeDirectory(bundle, { recursive: true })
  let total = 0
  for (const name of ["index.html", "app.css", "app.js", "manifest.webmanifest"]) {
    const small = Bun.gzipSync(new Uint8Array(yield* files.readFile(`${site}/${name}`)), { level: 9 })
    total += small.length
    yield* files.writeFile(`${bundle}/${name}.gz`, small)
  }
  yield* files.copyFile(`${site}/icon.png`, `${bundle}/icon.png`)
  yield* Effect.log(`App: ${Math.ceil(total / 1024)} KB compressed`)
})

/** The app on this computer, updated as it is edited. */
export const runApp = run("bun", ["run", "dev"], { cwd: pwa })

export const testOurs = Effect.gen(function*() {
  yield* run("tsc", ["--noEmit"])
  yield* buildApp
  yield* Effect.all(
    [run("bun", ["run", "check"], { cwd: ui }), run("bun", ["run", "check"], { cwd: pwa })],
    { concurrency: 2 }
  )
  yield* run("cargo", ["test", "--quiet"])
  yield* testGrid
})
