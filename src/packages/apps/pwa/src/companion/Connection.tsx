/** Whether the app and Picco are connected, in the words that Picco uses too, and what to do if they are not. */
import { createSheet, Group, Row, Sheet, StatusLine } from "@paperside/ui"
import { createEffect } from "solid-js"
import { away, near } from "@pwa/picco/presence.ts"
import { Step } from "@pwa/Step.tsx"
import { sync } from "./companion.ts"
import { library } from "./library.ts"
import { reader } from "./settings.ts"
import { transfer } from "./uploads.ts"

const sheet = createSheet()

/** Shows how to connect. */
export const askToConnect = () => void sheet.open()

/** The button that asks for it: it either syncs, or shows how to connect. */
export const syncOrConnect = async () => {
  await sync.start()
  if (away()) askToConnect()
}

const state = () => {
  const waits = transfer.uploads.some((upload) => !upload.error) || library.pending() > 0 || reader.waiting() > 0
  if (near()) return sync.asked() || waits || !sync.done() ? "Connected · Syncing…" : "Connected · Synced"
  if (sync.asked() || !away()) return "Connecting…"
  return waits ? "Not connected · Changes wait" : "Not connected"
}

export const Connection = () => (
  <StatusLine
    text={state()}
    on={near()}
    action={away() && !sync.asked() ? { title: "Connect", onPress: askToConnect } : undefined}
  />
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
            <Step number={1} title="Turn on Sync on Picco" note="The switch is at the bottom of its home screen." />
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
