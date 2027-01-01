/** The app that reads books on Picco: how it shows them, and where it finds more. */
import { CatalogIcon, Group, Page, Row, Tile } from "@paperside/ui"
import { For } from "solid-js"
import { Connection } from "@pwa/companion/Connection.tsx"
import { FromPicco } from "@pwa/settings/FromPicco.tsx"
import { CategoryTile, ofBooks } from "@pwa/settings/Settings.tsx"

export const BooksPage = () => (
  <Page title="Books" back="/apps" action={<Connection />}>
    <FromPicco>
      <Group>
        <For each={ofBooks()}>
          {(category) => (
            <Row
              href={`/apps/books/${encodeURIComponent(category)}`}
              title={category}
              icon={<CategoryTile name={category} />}
            />
          )}
        </For>
        <Row
          href="/apps/books/catalogs"
          title="Book Catalogs"
          icon={<Tile color="orange" children={<CatalogIcon />} />}
        />
      </Group>
    </FromPicco>
  </Page>
)
