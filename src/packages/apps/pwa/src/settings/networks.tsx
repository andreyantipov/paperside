import { createMemo, For, refresh, Show } from "solid-js"
import { picco, run } from "../picco/picco.ts"
import { Group, Page } from "../ui/ui.tsx"
import { EntryForm, EntryRow } from "./entry-form.tsx"

export function Networks() {
  const networks = createMemo(() => run(picco.networks))
  const changed = (work: Promise<unknown>) => work.then(() => refresh(networks))
  return (
    <Page title="Wi-Fi networks" back="/settings">
      <Show when={networks().length > 0}>
        <Group>
          <For each={networks()}>
            {(network) => (
              <EntryRow onRemove={() => changed(run(picco.removeNetwork(network.index)))}>{network.ssid}</EntryRow>
            )}
          </For>
        </Group>
      </Show>
      <EntryForm
        title="Add a network"
        fields={[
          { name: "ssid", label: "Name", required: true },
          { name: "password", label: "Password", type: "password" }
        ]}
        onSubmit={(network) => changed(run(picco.addNetwork(network)))}
      />
    </Page>
  )
}
