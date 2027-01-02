/** Builds paperside.app, and checks the code. */
import { Effect } from "effect"
import { testCompanion } from "./companion.ts"
import { testGrid } from "./grid.ts"
import { root, run, www } from "./project.ts"

const pwa = `${root}/src/packages/apps/pwa`
const site = `${root}/src/packages/apps/site`
const ui = `${root}/src/packages/libs/ui`

/** The page of the project, and the iPhone app below it at `/app`. */
export const buildSite = Effect.gen(function* () {
  const into = (folder: string) => ["run", "build", "--outDir", folder, "--emptyOutDir", "--logLevel", "warn"]
  yield* run("pnpm", into(www), { cwd: site })
  yield* run("pnpm", into(`${www}/app`), { cwd: pwa })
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
  yield* buildSite
  yield* Effect.all(
    [ui, pwa, site].map((cwd) => run("pnpm", ["run", "check"], { cwd })),
    { concurrency: 3 }
  )
  yield* run("cargo", ["test", "--quiet"])
  yield* testGrid
  yield* testCompanion
})
