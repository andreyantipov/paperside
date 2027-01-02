/** Whether the app and Picco are connected, and what to do if they are not. */
import { Button, createSheet, PromptSheet, SyncIcon } from "@paperside/ui"
import { createEffect } from "solid-js"
import { isStranger } from "@pwa/picco/link.ts"
import { away, near } from "@pwa/picco/presence.ts"
import { apps } from "./apps.ts"
import { sync } from "./companion.ts"
import { isArriving, partOfAll } from "./downloads.ts"
import { library } from "./library.ts"
import { reader } from "./settings.ts"
import { texts } from "./texts.ts"
import { transfer } from "./uploads.ts"

const sheet = createSheet()

/** Shows how to connect. */
export const askToConnect = () => void sheet.open()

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

/** It looks for Picco all the time, and closes by itself as soon as they are connected. */
export function ConnectSheet() {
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
    const tryNow = sync.asked()
      ? { title: "Connecting…", disabled: true }
      : { title: "Try Now", onPress: () => void sync.start() }
    if (isStranger())
      return {
        title: "Scan the code on Picco",
        text: "Open Sync there and point the Camera at the code. Then add Paperside to the Home Screen again.",
        action: tryNow
      }
    return {
      title: "Connect to Picco",
      text: `Open Sync on Picco and keep it near. Away from home, join ${reader.status()?.network ?? "its Wi-Fi"}: the code is there, too.`,
      action: tryNow
    }
  }
  return (
    <PromptSheet
      controller={sheet}
      state={near() ? "done" : "working"}
      title={look().title}
      text={look().text}
      action={look().action}
    />
  )
}
