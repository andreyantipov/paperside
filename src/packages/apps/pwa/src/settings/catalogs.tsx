import { createMemo, For, refresh, Show } from "solid-js"
import { picco, run } from "../picco/picco.ts"
import { Group, Page } from "../ui/ui.tsx"
import { EntryForm, EntryRow } from "./entry-form.tsx"

export function Catalogs() {
  const catalogs = createMemo(() => run(picco.catalogs))
  const changed = (work: Promise<unknown>) => work.then(() => refresh(catalogs))
  return (
    <Page title="Book catalogs" back="/settings">
      <Show when={catalogs().length > 0}>
        <Group>
          <For each={catalogs()}>
            {(catalog) => (
              <EntryRow onRemove={() => changed(run(picco.removeCatalog(catalog.index)))}>
                {catalog.name || catalog.url}
                <small>{catalog.url}</small>
              </EntryRow>
            )}
          </For>
        </Group>
      </Show>
      <EntryForm
        title="Add an OPDS catalog"
        fields={[
          { name: "url", label: "Address", type: "url", required: true },
          { name: "name", label: "Name" },
          { name: "username", label: "User name" },
          { name: "password", label: "Password", type: "password" }
        ]}
        onSubmit={(catalog) => changed(run(picco.addCatalog(catalog)))}
      />
    </Page>
  )
}
