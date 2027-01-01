import { reader } from "@pwa/companion/settings.ts"
import { EntriesPage } from "./EntriesPage.tsx"

export const Catalogs = () => (
  <EntriesPage
    title="Book Catalogs"
    back="/apps/books"
    empty="Add an OPDS catalog to download books on Picco itself."
    entries={reader.catalogs()}
    row={({ name, url }) => ({ title: name || url, note: url })}
    onRemove={(catalog) => reader.removeCatalog(catalog)}
    form={{
      title: "Add Catalog",
      fields: [
        { name: "url", label: "Address", type: "url", required: true },
        { name: "name", label: "Name" },
        { name: "username", label: "User Name" },
        { name: "password", label: "Password", type: "password" }
      ],
      onSubmit: (catalog) => reader.addCatalog(catalog)
    }}
  />
)
