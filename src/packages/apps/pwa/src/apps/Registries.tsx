/** Where the apps come from. Anybody can have a registry, which is a repository on GitHub. */
import { EntriesPage } from "@pwa/settings/EntriesPage.tsx"
import { addRegistry, registries, removeRegistry } from "@pwa/picco/registry.ts"

export const Registries = () => (
  <EntriesPage
    title="Registries"
    back="/apps"
    empty="Add one to get apps from it."
    isHere
    entries={registries()}
    row={({ name, source }) => (name ? { title: name, note: source } : { title: source })}
    onRemove={async ({ source }) => removeRegistry(source)}
    form={{
      title: "Add Registry",
      note: "Its name on GitHub. Apps see neither your books nor the internet, but only add what you trust.",
      fields: [{ name: "address", label: "Name", required: true }],
      onSubmit: ({ address }) => addRegistry(address)
    }}
  />
)
