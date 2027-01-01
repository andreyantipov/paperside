/** Whether the app and Picco are connected, and what to do if they are not. */
import { Button, CameraIcon, createSheet, Group, Row, Sheet, SyncIcon, Tile, WifiIcon } from "@paperside/ui"
import type { JSX } from "@solidjs/web"
import { createEffect } from "solid-js"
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

const Way = (props: { icon: JSX.Element; title: string; note: string }) => (
  <Row title={props.title} note={props.note} icon={<Tile color="blue">{props.icon}</Tile>} />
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
            <Way
              icon={<SyncIcon />}
              title="Open Sync on Picco"
              note="If your iPhone knows its network, it joins by itself."
            />
          </Group>
          <Group title="The first time">
            <Way
              icon={<CameraIcon />}
              title="Scan the code on Picco"
              note="With the Camera app of your iPhone. Tap Join when it asks."
            />
            <Way
              icon={<WifiIcon />}
              title={`Or join ${network() ?? "its network"}`}
              note="In Settings, Wi-Fi. The password is on Picco, below the code."
            />
          </Group>
          <Group>
            <Row title={sync.asked() ? "Connecting…" : "Try Now"} color="blue" onPress={() => void sync.start()} />
          </Group>
        </>
      )}
    </Sheet>
  )
}
