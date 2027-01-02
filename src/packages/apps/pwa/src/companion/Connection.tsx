/** Whether the app and Picco are connected, and what to do if they are not. */
import { Button, CodeScanner, createSheet, PromptSheet, SyncIcon } from "@paperside/ui"
import { createEffect, createSignal, onSettled } from "solid-js"
import { isStranger } from "@pwa/picco/link.ts"
import { pairing, pairWith } from "@pwa/picco/pairing.ts"
import { away, near } from "@pwa/picco/presence.ts"
import { apps } from "./apps.ts"
import { sync } from "./companion.ts"
import { isArriving, partOfAll } from "./downloads.ts"
import { library } from "./library.ts"
import { reader } from "./settings.ts"
import { texts } from "./texts.ts"
import { transfer } from "./uploads.ts"

const sheet = createSheet()
/** The camera is on, and what it has seen so far, if that was no help. */
const [camera, setCamera] = createSignal<"off" | "looks" | "other" | "forbidden">("off")
const isLooking = () => camera() === "looks" || camera() === "other"

/** Shows how to connect. */
export const askToConnect = () => {
  setCamera("off")
  void sheet.open()
}

/** In words, for who cannot see the button. */
const state = () => {
  const waits =
    transfer.uploads.some((upload) => !upload.error) ||
    library.pending() > 0 ||
    reader.waiting() > 0 ||
    apps.waiting() > 0 ||
    texts.waiting() > 0
  if (near()) return isSyncing() ? "Connected, syncing" : waits ? "Connected, changes wait" : "Connected, synced"
  if (sync.asked() || !away()) return "Connecting"
  return waits ? "Not connected, changes wait" : "Not connected"
}

/** Only while something really goes back and forth, not for every look at Picco. */
const isSyncing = () =>
  sync.asked() || (near() && (!sync.done() || isArriving() || transfer.uploads.some((upload) => !upload.error)))

/**
 * On every page: a green light means that Picco is there. It turns while they sync, and while books come, a ring around
 * it shows how many of them are here. Without Picco it helps.
 */
export const Connection = () => (
  <Button
    kind="round"
    label="Sync"
    state={state()}
    on={near()}
    busy={isSyncing()}
    progress={partOfAll()}
    onPress={async () => void ((await sync.start()) || askToConnect())}
  >
    <SyncIcon />
  </Button>
)

/** Long enough to see that it has worked. */
const SEEN = 1600

/** It opens by itself until there is a Picco. It looks for it all the time, and closes by itself as soon as they are connected. */
export function ConnectSheet() {
  onSettled(() => void (pairing || askToConnect()))
  createEffect(near, (isNear) => {
    if (!isNear) return
    const closing = setTimeout(() => sheet.close(), SEEN)
    return () => clearTimeout(closing)
  })
  const look = () => {
    if (near())
      return {
        title: "Connected",
        text: "Your books go back and forth by themselves.",
        action: { title: "Done", onPress: () => sheet.close() }
      }
    if (isLooking())
      return {
        title: "Scan the Code",
        text:
          camera() === "other" ? "That is another code. Scan the one for the app." : "Open Sync on Picco. It shows it.",
        other: { title: "Cancel", onPress: () => setCamera("off") }
      }
    const scan = { title: "Scan Code", onPress: () => setCamera("looks") }
    if (camera() === "forbidden")
      return { title: "No Camera", text: "Allow it for Paperside in Settings, then try again.", action: scan }
    const tryNow = sync.asked()
      ? { title: "Connecting…", disabled: true }
      : { title: "Try Now", onPress: () => void sync.start() }
    if (isStranger())
      return {
        title: "Connect to Picco",
        text: "Open Sync on Picco and scan the code that it shows.",
        action: scan
      }
    return {
      title: "Connect to Picco",
      text: `Open Sync on Picco and keep it near. Away from home, join ${reader.status()?.network ?? "its Wi-Fi"}: the code is there, too.`,
      action: tryNow,
      other: scan
    }
  }
  return (
    <PromptSheet
      controller={sheet}
      state={near() ? "done" : "working"}
      title={look().title}
      text={look().text}
      action={look().action}
      other={look().other}
      picture={
        isLooking() ? (
          <CodeScanner
            onCode={(text) => pairWith(text) || setCamera("other")}
            onTrouble={() => setCamera("forbidden")}
          />
        ) : undefined
      }
    />
  )
}
