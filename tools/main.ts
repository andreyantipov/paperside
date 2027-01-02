/** Every command of the project. `pnpm run` lists the short names. */
import { NodeRuntime, NodeServices } from "@effect/platform-node"
import { Effect } from "effect"
import { Command, Flag } from "effect/cli"
import { buildSite, fix, lint, runApp, testOurs } from "./app.ts"
import { testCompanion } from "./companion.ts"
import { runEmulator } from "./emulator.ts"
import { testGrid } from "./grid.ts"
import { testOptics } from "./optics.ts"
import project from "#package" with { type: "json" }
import { bootFirmware, buildFirmware, buildRelease, testCrossPoint } from "./firmware.ts"

const command = <E, R>(name: string, description: string, effect: Effect.Effect<void, E, R>) =>
  Command.make(name, {}, () => effect).pipe(Command.withDescription(description))

const test = Command.make(
  "test",
  { all: Flag.Boolean("all").pipe(Flag.withDescription("Also run CrossPoint's tests"), Flag.withDefault(false)) },
  ({ all }) => (all ? testOurs.pipe(Effect.andThen(testCrossPoint)) : testOurs)
).pipe(Command.withDescription("Test our code"))

Command.make("paperside").pipe(
  Command.withDescription("Build, run and test Paperside. Flashing a real Picco is deliberately not here."),
  Command.withSubcommands([
    command("app", "Run the iPhone app with an emulated Picco", Effect.all([runEmulator, runApp], { concurrency: 2 })),
    command("build", "Build the BOOX Picco firmware", buildFirmware),
    command("site", "Build paperside.app with the iPhone app", buildSite),
    command("emulator", "Run the built firmware in the emulator", runEmulator),
    command("companion", "Take Picco away from the app and bring it back", Effect.andThen(buildSite, testCompanion)),
    command("grid", "Find what is wrong with the grid of the app", Effect.andThen(buildSite, testGrid)),
    command("optics", "Look at the ink on the screens of Picco", testOptics),
    command("lint", "Find what breaks the rules of the project", lint),
    command("fix", "Format the code and correct what the linter can", fix),
    command(
      "check",
      "Test, build and boot the firmware",
      lint.pipe(
        Effect.andThen(testOurs),
        Effect.andThen(buildFirmware),
        Effect.andThen(bootFirmware),
        Effect.andThen(testOptics)
      )
    ),
    command("release", "Build and boot the files of a release", buildRelease),
    test
  ]),
  Command.run({ version: project.version }),
  Effect.provide(NodeServices.layer),
  NodeRuntime.runMain
)
