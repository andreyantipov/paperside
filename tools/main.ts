/** Every command of the project. `bun run` lists the short names. */
import { BunRuntime, BunServices } from "@effect/platform-bun"
import { Effect } from "effect"
import { Command, Flag } from "effect/cli"
import { runApp, testOurs } from "./app.ts"
import { runEmulator } from "./emulator.ts"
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
    command("app", "Run the iPhone app and its server on this computer", runApp),
    command("build", "Build the BOOX Picco firmware", buildFirmware),
    command("emulator", "Show the built firmware in the browser", runEmulator),
    command("check", "Test, build and boot the firmware", Effect.andThen(Effect.andThen(testOurs, buildFirmware), bootFirmware)),
    test
  ]),
  Command.run({ version: "0.1.0" }),
  Effect.provide(BunServices.layer),
  BunRuntime.runMain
)
