import { picco, run } from "@pwa/picco/picco.ts"
import { EntriesPage } from "./EntriesPage.tsx"

export const Networks = () => (
  <EntriesPage
    title="Wi-Fi"
    empty="Picco joins the networks that you add here."
    load={() => run(picco.networks)}
    row={(network) => ({ title: network.ssid })}
    onRemove={(network) => run(picco.removeNetwork(network.index))}
    form={{
      title: "Add Network",
      fields: [
        { name: "ssid", label: "Name", required: true },
        { name: "password", label: "Password", type: "password" }
      ],
      onSubmit: (network) => run(picco.addNetwork(network))
    }}
  />
)
