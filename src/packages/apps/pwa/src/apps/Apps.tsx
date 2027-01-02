/** The apps of Picco, and those that it can have. Each has its own page, with its settings or with what is in it. */
import {
  AppsIcon,
  Button,
  DotsIcon,
  CatalogIcon,
  Menu,
  Detail,
  Group,
  Notice,
  Page,
  PixelIcon,
  Ring,
  Row,
  Tile
} from "@paperside/ui"
import { useNavigate } from "@solidjs/router"
import { For, Show } from "solid-js"
import books from "@apps/books/app.json"
import booksIcon from "@apps/books/icon.txt?raw"
import { apps } from "@pwa/companion/apps.ts"
import { Connection } from "@pwa/companion/Connection.tsx"

export const AppTile = (props: { icon: ReadonlyArray<string> }) => (
  <Tile color="paper">
    <PixelIcon rows={props.icon} />
  </Tile>
)

export function Apps() {
  const navigate = useNavigate()
  return (
    <Page
      title="Apps"
      action={
        <>
          <Menu
            label="More"
            icon={<DotsIcon />}
            items={[{ title: "Registries", icon: CatalogIcon, onSelect: () => navigate("/apps/registries") }]}
          />
          <Connection />
        </>
      }
    >
      <Group title="On Picco">
        <Row href="/apps/books" title={books.name} icon={<AppTile icon={booksIcon.trimEnd().split("\n")} />} />
        <For each={apps.installed()} keyed={(app) => app.id}>
          {(app) => (
            <Row href={`/apps/${app().id}`} title={app().name} icon={<AppTile icon={app().icon} />}>
              <Show when={apps.newer(app().id)}>{(newer) => <Detail text={newer().version} />}</Show>
            </Row>
          )}
        </For>
      </Group>
      <Show
        when={apps.more()}
        fallback={
          <Notice icon={<AppsIcon />} title="No Internet" text="The list of apps comes once your iPhone is online." />
        }
      >
        {(more) => (
          <Show when={more().length > 0}>
            <Group title="More">
              <For each={more()} keyed={(app) => app.id}>
                {(app) => (
                  <Row
                    title={app().name}
                    note={app().summary}
                    icon={<AppTile icon={app().icon} />}
                    error={apps.problem(app().id)}
                  >
                    <Get id={app().id} title="Get" />
                  </Row>
                )}
              </For>
            </Group>
          </Show>
        )}
      </Show>
    </Page>
  )
}

/** Brings an app to the iPhone, from where it goes to Picco by itself. */
export const Get = (props: { id: string; title: string }) => (
  <Show
    when={apps.progress(props.id)}
    fallback={
      <Show
        when={apps.isWaiting(props.id)}
        fallback={
          <Button kind="small" onPress={() => void apps.get(props.id)}>
            {props.title}
          </Button>
        }
      >
        <Detail text="Waits for Picco" />
      </Show>
    }
  >
    {(part) => <Ring value={part()} />}
  </Show>
)
