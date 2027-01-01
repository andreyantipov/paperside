/** One app that was added: its texts, if it has some, and what can be done with it. */
import {
  Button,
  createAlert,
  DeleteAlert,
  Detail,
  Group,
  Notice,
  Page,
  PlusIcon,
  RemovableRow,
  Row
} from "@paperside/ui"
import { useNavigate, useParams } from "@solidjs/router"
import { For, Show } from "solid-js"
import { apps } from "@pwa/companion/apps.ts"
import { Connection } from "@pwa/companion/Connection.tsx"
import { texts } from "@pwa/companion/texts.ts"
import { Get } from "./Apps.tsx"

export function AppPage() {
  const params = useParams()
  const navigate = useNavigate()
  const id = () => params["app"] ?? ""
  const app = () => apps.installed().find((one) => one.id === id())
  const removal = createAlert()
  const write = async () => navigate(`/apps/${id()}/${encodeURIComponent(await texts.create(id()))}`)
  return (
    <Page
      title={app()?.name ?? "App"}
      back="/apps"
      action={
        <>
          <Connection />
          <Show when={app()?.texts}>
            <Button kind="round" label="New Note" onPress={write}>
              <PlusIcon />
            </Button>
          </Show>
        </>
      }
    >
      <Show when={app()} fallback={<Notice title="Not on Picco" text="You can add it again in Apps." />}>
        {(app) => (
          <>
            <Show when={app().texts}>
              <Show
                when={texts.of(id()).length > 0}
                fallback={<Notice title="Nothing Here Yet" text="Tap + to write. It is on Picco a moment later." />}
              >
                <Group note="Swipe left to delete.">
                  <For each={texts.of(id())} keyed={(text) => text.name}>
                    {(text) => (
                      <RemovableRow
                        title={text().title}
                        note={text().note}
                        href={`/apps/${id()}/${encodeURIComponent(text().name)}`}
                        onRemove={() => texts.remove(id(), text().name)}
                      />
                    )}
                  </For>
                </Group>
              </Show>
            </Show>
            <Group>
              <Row title="Version" error={apps.problem(id())}>
                <Show when={apps.newer(id())} fallback={<Detail text={app().version} />}>
                  <Get id={id()} title="Update" />
                </Show>
              </Row>
              <Row title="Delete" color="red" onPress={() => void removal.open()} />
            </Group>
          </>
        )}
      </Show>
      <DeleteAlert
        controller={removal}
        title={() => `Delete “${app()?.name}” from Picco?`}
        text={() =>
          app()?.texts ? "What you have written stays on this iPhone." : "You can add it again at any time."
        }
        onConfirm={async () => {
          await apps.remove(id())
          navigate("/apps")
        }}
      />
    </Page>
  )
}
