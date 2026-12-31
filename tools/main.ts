/** Every command of the project. `bun run` lists the short names. */
import { BunRuntime, BunServices } from "@effect/platform-bun"
import { Effect } from "effect"
import { Command, Flag } from "effect/cli"
import { buildApp, runApp, testOurs } from "./app.ts"
import { runEmulator } from "./emulator.ts"
import { testGrid } from "./grid.ts"
import { bootFirmware, buildFirmware, testCrossPoint } from "./firmware.ts"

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
    command("emulator", "Run the built firmware in the emulator", runEmulator),
    command("grid", "Find what is wrong with the grid of the app", Effect.andThen(buildApp, testGrid)),
    command("check", "Test, build and boot the firmware", Effect.andThen(Effect.andThen(testOurs, buildFirmware), bootFirmware)),
    test
  ]),
  Command.run({ version: "0.1.0" }),
  Effect.provide(BunServices.layer),
  BunRuntime.runMain
)
