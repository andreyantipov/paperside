import type { JSX } from "@solidjs/web"
import { For, Show } from "solid-js"
import { Group, Row } from "../../layout/List/list.tsx"
import { Sheet } from "../Sheet/sheet.tsx"

export interface Action {
  readonly title: string
  readonly icon: () => JSX.Element
  readonly onPress?: () => void
  /** A file that is saved instead. */
  readonly href?: string
  readonly download?: string
}

/** What can be done with one thing. An action that loses something stands apart, in red. */
export const ActionSheet = (props: {
  title: string
  open: boolean
  onClose: () => void
  actions: ReadonlyArray<Action>
  destructive?: Action
}) => (
  <Sheet title={props.title} open={props.open} onClose={() => props.onClose()}>
    <Group>
      <For each={props.actions}>{(action) => <Row {...action} icon={action.icon()} color="blue" />}</For>
    </Group>
    <Show when={props.destructive}>
      {(action) => (
        <Group>
          <Row {...action()} icon={action().icon()} color="red" />
        </Group>
      )}
    </Show>
  </Sheet>
)
