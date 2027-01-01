import { reader } from "@pwa/companion/settings.ts"
import { EntriesPage } from "./EntriesPage.tsx"

export const Networks = () => (
  <EntriesPage
    title="Wi-Fi"
    back="/settings"
    empty="Picco joins the networks that you add here."
    entries={reader.networks()}
    row={({ ssid }) => ({ title: ssid })}
    onRemove={(network) => reader.removeNetwork(network.ssid)}
    form={{
      title: "Add Network",
      fields: [
        { name: "ssid", label: "Name", required: true },
        { name: "password", label: "Password", type: "password" }
      ],
      onSubmit: (network) => reader.addNetwork(network)
    }}
  />
)
