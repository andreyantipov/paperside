/** A text of an app. It is kept while it is written, and is on Picco a moment later. */
import { Button, ChecklistIcon, Group, Notice, Page, TextArea, type Writing } from "@paperside/ui"
import { useParams } from "@solidjs/router"
import { onCleanup, Show } from "solid-js"
import { Connection } from "@pwa/companion/Connection.tsx"
import { texts } from "@pwa/companion/texts.ts"
import { check, nextItem, shownOf, textOf, toggleItem } from "./checklist.ts"

export function TextPage() {
  const params = useParams()
  const [app, name] = [params["app"] ?? "", params["name"] ?? ""]
  const text = () => texts.textOf(app, name)
  let change: (edit: (now: Writing) => Writing) => void = () => {}
  // One without a word was opened by mistake.
  onCleanup(() => {
    if (texts.textOf(app, name)?.trim() === "") void texts.remove(app, name)
  })
  return (
    <Page
      title="Note"
      back={`/apps/${app}`}
      action={
        <>
          <Connection />
          <Button kind="round" label="Checklist" onPress={() => change(toggleItem)}>
            <ChecklistIcon />
          </Button>
        </>
      }
    >
      <Show when={text() !== undefined} fallback={<Notice title="Deleted" text="This note is no longer there." />}>
        <Group note="The first line is the title.">
          <TextArea
            label="Note"
            placeholder="Write here"
            value={shownOf(text() ?? "")}
            onChange={(shown) => void texts.write(app, name, textOf(shown))}
            onReturn={nextItem}
            onPress={check}
            ref={(edit) => void (change = edit)}
          />
        </Group>
      </Show>
    </Page>
  )
}
