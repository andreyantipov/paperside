import { picco, run } from "@pwa/picco/picco.ts"
import { EntriesPage } from "./EntriesPage.tsx"

export const Catalogs = () => (
  <EntriesPage
    title="Book Catalogs"
    empty="Add an OPDS catalog to download books on Picco itself."
    load={() => run(picco.catalogs)}
    row={(catalog) => ({ title: catalog.name || catalog.url, note: catalog.url })}
    onRemove={(catalog) => run(picco.removeCatalog(catalog.index))}
    form={{
      title: "Add Catalog",
      fields: [
        { name: "url", label: "Address", type: "url", required: true },
        { name: "name", label: "Name" },
        { name: "username", label: "User Name" },
        { name: "password", label: "Password", type: "password" }
      ],
      onSubmit: (catalog) => run(picco.addCatalog(catalog))
    }}
  />
)
