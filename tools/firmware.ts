/** Builds the firmware: CrossPoint from the flake, our patches and `src/cargo/os`. */
import { Effect, FileSystem, Schedule } from "effect"
import { buildApp } from "./app.ts"
import { addNotices, revisions } from "./notices.ts"
import { cache, read, root, run } from "./project.ts"
import project from "#package" with { type: "json" }

const work = `${cache}/firmware`
/** `picco` logs more and waits for a computer on USB. `picco-gh_release` is what people install. */
type Build = "picco" | "picco-gh_release"
const output = (build: Build) => `${work}/.pio/build/${build}`
/** The folder also holds the layout of the flash, which the emulator needs too. */
export const firmware = output("picco")

const environment = (name: string) => process.env[name] ?? ""

const target = "xtensa-esp32s3-espidf"
/** Paperside's own code, as one library for the firmware to link. */
const buildOs = Effect.gen(function* () {
  const files = yield* FileSystem.FileSystem
  const crate = ["-p", "paperside-os", "--lib", "--crate-type", "staticlib"]
  yield* run("cargo", ["rustc", "--release", ...crate, "--target", target, "-Zbuild-std=std,panic_abort"])
  yield* files.makeDirectory(`${work}/.paperside`, { recursive: true })
  const library = "libpaperside_os.a"
  yield* files.copyFile(`${cache}/cargo/${target}/release/${library}`, `${work}/.paperside/${library}`)
})

/** PlatformIO writes into its project, so it gets a writable copy. Unchanged files keep their time. */
const copySource = Effect.gen(function* () {
  const files = yield* FileSystem.FileSystem
  const source = yield* read("nix", ["build", `${root}#firmware-src`, "--no-link", "--print-out-paths"])
  const sync = ["-rl", "--checksum", "--delete", "--chmod=u+w"]
  yield* files.makeDirectory(work, { recursive: true })
  const ours = ["/.pio", "/.cache", "/.paperside", "/src/paperside"].map((path) => `--exclude=${path}`)
  yield* run("rsync", [...sync, ...ours, `${source}/`, `${work}/`])
  yield* run("rsync", [...sync, `${root}/src/cargo/os/bridge/`, `${work}/src/paperside/`])
})

/** The toolchain is made of ordinary Linux programs, so NixOS runs them in the flake's sandbox. */
const python = (command: string, args: ReadonlyArray<string>, more: Record<string, string> = {}) => {
  const sandbox = environment("PAPERSIDE_SANDBOX")
  const env = {
    ...more,
    PAPERSIDE_VERSION: project.version,
    PLATFORMIO_CORE_DIR: `${cache}/platformio`,
    UV_PYTHON_DOWNLOADS: "never",
    PATH: `${cache}/venv/bin:${environment("PATH")}`
  }
  return sandbox === "" ? run(command, args, { env }) : run(sandbox, [command, ...args], { env })
}
const pio = (...args: ReadonlyArray<string>) => python(`${cache}/venv/bin/pio`, args)

const installToolchain = Effect.fn("installToolchain")(function* (build: Build) {
  const files = yield* FileSystem.FileSystem
  const pins = yield* files.readFileString(`${root}/tools/platformio.txt`)
  const stamp = `${cache}/venv/.pins`
  const installed = yield* files.readFileString(stamp).pipe(Effect.orElseSucceed(() => ""))
  if (installed !== pins) {
    yield* python("uv", ["venv", "--quiet", "--clear", "--python", environment("PAPERSIDE_PYTHON"), `${cache}/venv`])
    const list = ["--python", `${cache}/venv/bin/python`, "-r", `${root}/tools/platformio.txt`]
    yield* python("uv", ["pip", "install", "--quiet", ...list])
    yield* files.writeFileString(stamp, pins)
  }
  // macOS can crash a process that forks after using the network, as PlatformIO does while it
  // downloads. A second try continues where the first one stopped.
  yield* pio("pkg", "install", "-d", work, "-e", build).pipe(Effect.retry(Schedule.recurs(2)))
})

const make = Effect.fn("make")(function* (build: Build) {
  yield* buildApp
  yield* Effect.all([copySource.pipe(Effect.andThen(installToolchain(build))), buildOs], { concurrency: 2 })
  yield* pio("run", "-d", work, "-e", build)
})
export const buildFirmware = make("picco")

/** Boots the firmware without a window and checks what it does. */
const boot = Effect.fn("boot")(function* (build: Build) {
  const files = yield* FileSystem.FileSystem
  const out = `${root}/build/boot`
  yield* files.remove(out, { recursive: true, force: true })
  yield* files.makeDirectory(`${root}/build`, { recursive: true })
  yield* run("eink-qemu", [
    "run",
    output(build),
    "--machine",
    "picco",
    "--out",
    out,
    "--script",
    `${root}/tools/boot.txt`
  ])
})
export const bootFirmware = boot("picco")

/** The files of a release on GitHub, in `build/release`. Picco looks for its update by this name. */
export const buildRelease = Effect.gen(function* () {
  const files = yield* FileSystem.FileSystem
  const build = "picco-gh_release"
  yield* make(build)
  yield* boot(build)
  const out = `${root}/build/release`
  yield* files.remove(out, { recursive: true, force: true })
  yield* files.makeDirectory(out, { recursive: true })
  const packages = `${cache}/platformio/packages`
  const file = `paperside-${project.version}-picco.bin`
  yield* files.copyFile(`${output(build)}/firmware.bin`, `${out}/${file}`)
  // The app on the iPhone reads this to learn of the release.
  const { size } = yield* files.stat(`${out}/${file}`)
  yield* files.writeFileString(
    `${out}/latest.json`,
    JSON.stringify({ version: project.version, file, size: Number(size) })
  )
  // Only the first installation needs these two: the layout of the flash, and which half of it starts.
  yield* files.copyFile(`${output(build)}/partitions.bin`, `${out}/partitions.bin`)
  yield* files.copyFile(
    `${packages}/framework-arduinoespressif32/tools/partitions/boot_app0.bin`,
    `${out}/boot_app0.bin`
  )
  const notices = `${work}/scripts/build_release_license.py`
  yield* python(
    `${cache}/venv/bin/python`,
    [notices, "--env", build, "--repository", "andreyantipov/paperside", "--output", `${out}/LICENSE`],
    yield* revisions
  )
  yield* addNotices(`${out}/LICENSE`)
})

/** CrossPoint's own tests, on the patched source. */
export const testCrossPoint = Effect.gen(function* () {
  yield* copySource
  const env = {
    // One suite links plain "expat" and expects it in a system folder.
    CPATH: environment("PAPERSIDE_EXPAT_INCLUDE"),
    LIBRARY_PATH: environment("PAPERSIDE_EXPAT_LIB"),
    // The tests need std::from_chars for floats, which macOS has since 26.
    ...(process.platform === "darwin" ? { MACOSX_DEPLOYMENT_TARGET: "26.0" } : {})
  }
  const out = `${root}/build/test`
  const settings = {
    CMAKE_BUILD_TYPE: "Release",
    CMAKE_C_COMPILER: environment("PAPERSIDE_CC"),
    CMAKE_CXX_COMPILER: environment("PAPERSIDE_CXX"),
    CMAKE_PREFIX_PATH: environment("PAPERSIDE_LIBS")
  }
  const flags = Object.entries(settings).map(([name, value]) => `-D${name}=${value}`)
  yield* run("cmake", ["-S", `${work}/test`, "-B", out, "-G", "Ninja", ...flags], { env })
  yield* run("cmake", ["--build", out], { env })
  yield* run("ctest", ["--test-dir", out, "--output-on-failure", "-j"], { env })
})
