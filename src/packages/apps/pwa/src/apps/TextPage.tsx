/** What was written in an app on Picco, to read it here. */
import { Group, Lines, Notice, Page } from "@paperside/ui"
import { useParams } from "@solidjs/router"
import { Show } from "solid-js"
import { Connection } from "@pwa/companion/Connection.tsx"
import { texts } from "@pwa/companion/texts.ts"

export function TextPage() {
  const params = useParams()
  const app = () => params["app"] ?? ""
  const lines = () => texts.linesOf(app(), params["name"] ?? "")
  return (
    <Page title={lines()?.[0]?.text ?? "Note"} back={`/apps/${app()}`} action={<Connection />}>
      <Show when={lines()} fallback={<Notice title="Deleted" text="This note is no longer there." />}>
        {(lines) => (
          <Show when={lines().length > 1} fallback={<Notice title="Only a Title" text="Write the rest on Picco." />}>
            <Group>
              <Lines lines={lines().slice(1)} />
            </Group>
          </Show>
        )}
      </Show>
    </Page>
  )
}
