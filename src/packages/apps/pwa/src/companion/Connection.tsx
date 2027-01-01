/** Whether the app and Picco are connected, and what to do if they are not. */
import { Button, createSheet, Group, Row, Sheet, SyncIcon } from "@paperside/ui"
import { createEffect } from "solid-js"
import { away, near } from "@pwa/picco/presence.ts"
import { Step } from "@pwa/Step.tsx"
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

/** It closes by itself as soon as they are connected. */
export function ConnectSheet() {
  createEffect(near, (isNear) => void (isNear && sheet.close()))
  const network = () => reader.status()?.network
  return (
    <Sheet controller={sheet} title={() => "Connect to Picco"}>
      {() => (
        <>
          <Group note="This closes as soon as Picco answers.">
            <Step number={1} title="Open Sync on Picco" note="It is in the dock. Turn it on if it is off." />
            <Step
              number={2}
              title={`Join ${network() ?? "its network"}`}
              note="Your iPhone does it by itself after a moment. If not, choose it in Settings, Wi-Fi."
            />
            <Step number={3} title="Come back here" note="The app connects and syncs by itself." />
          </Group>
          <Group>
            <Row title={sync.asked() ? "Connecting…" : "Try Now"} color="blue" onPress={() => void sync.start()} />
          </Group>
        </>
      )}
    </Sheet>
  )
}
