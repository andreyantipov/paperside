/** The flash of an emulated Picco that the app has already met: it joins its network instead of showing the codes. */
import { crc32 } from "node:zlib"
import { Effect, FileSystem } from "effect"
import { cache } from "./project.ts"

/** The only network in the emulator, which has none of its own: see `wifi.json` in `card`. */
const NETWORK = "PICSimLabWifi"
const ENTRY = 32

/** The chip counts from all ones. */
const check = (bytes: Uint8Array) => {
  const sum = Buffer.alloc(4)
  sum.writeUInt32LE(crc32(bytes, 0xffffffff))
  return sum
}
const filled = (bytes: Uint8Array, length: number, by = 0xff) =>
  Buffer.concat([bytes, Buffer.alloc(length - bytes.length, by)])

const entry = (space: number, type: number, span: number, key: string, value: Uint8Array) => {
  const head = Buffer.from([space, type, span, 0xff])
  const rest = Buffer.concat([filled(Buffer.from(key), 16, 0), filled(value, 8)])
  return Buffer.concat([head, check(Buffer.concat([head, rest])), rest])
}
const text = (space: number, key: string, value: string) => {
  const bytes = Buffer.from(`${value}\0`)
  const count = Math.ceil(bytes.length / ENTRY)
  const size = Buffer.from([bytes.length, 0, 0xff, 0xff])
  return Buffer.concat([
    entry(space, 0x21, 1 + count, key, Buffer.concat([size, check(bytes)])),
    filled(bytes, count * ENTRY)
  ])
}

/** One page of the storage that ESP-IDF calls NVS, with what `Link.cpp` and `Radio.cpp` keep there. */
const memory = () => {
  const number = 0x01
  const entries = Buffer.concat([
    entry(0, number, 1, "paperside", Buffer.from([1])),
    entry(1, number, 1, "phoneKnown", Buffer.from([1])),
    text(1, "meetingPlace", NETWORK)
  ])
  // Two bits for each entry: 11 is empty, 10 is written.
  const written = Buffer.alloc(ENTRY, 0xff)
  for (let at = 0; at < entries.length / ENTRY; at++) written[at >> 2]! &= ~(1 << ((at % 4) * 2))
  const header = filled(Buffer.from([0, 0, 0, 0, 0xfe]), 24)
  return Buffer.concat([Buffer.from([0xfe, 0xff, 0xff, 0xff]), header, check(header), written, entries])
}

/** Takes the folder of a build. */
export const makeFlash = Effect.fn("makeFlash")(function* (build: string) {
  const files = yield* FileSystem.FileSystem
  const flash = Buffer.alloc(16 * 1024 * 1024, 0xff)
  const parts = { "bootloader.bin": 0, "partitions.bin": 0x8000, "firmware.bin": 0xe0000 }
  for (const [name, at] of Object.entries(parts)) flash.set(yield* files.readFile(`${build}/${name}`), at)
  flash.set(memory(), 0x9000)
  const path = `${cache}/flash.bin`
  yield* files.writeFile(path, flash)
  return path
})
