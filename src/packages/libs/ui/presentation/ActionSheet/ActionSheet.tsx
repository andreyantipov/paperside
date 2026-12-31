import type { JSX } from "@solidjs/web"
import { For, Show } from "solid-js"
import { Group, Row } from "@ui/layout/List/List.tsx"
import { Sheet, type SheetController } from "@ui/presentation/Sheet/Sheet.tsx"

export type Action = {
  readonly title: string
  readonly icon: () => JSX.Element
  readonly onPress?: () => void
  /** A file that is saved instead. */
  readonly href?: string
  readonly download?: string
}

/** What can be done with one thing. An action that loses something stands apart, in red.
 * The sheet closes before `onPress` runs, which can open the next one. */
export const ActionSheet = <Item,>(props: {
  controller: SheetController<Item>
  title: (item: Item) => string
  actions: (item: Item) => ReadonlyArray<Action>
  destructive?: (item: Item) => Action
}) => {
  const row = (action: Action, color: "blue" | "red") => {
    const { onPress } = action
    const press = () => {
      props.controller.close()
      onPress?.()
    }
    return <Row {...action} icon={action.icon()} color={color} {...(onPress ? { onPress: press } : {})} />
  }
  return (
    <Sheet controller={props.controller} title={props.title}>
      {(item: Item) => (
        <>
          <Show when={props.actions(item).length > 0}>
            <Group>
              <For each={props.actions(item)}>{(action) => row(action, "blue")}</For>
            </Group>
          </Show>
          <Show when={props.destructive}>{(destructive) => <Group>{row(destructive()(item), "red")}</Group>}</Show>
        </>
      )}
    </Sheet>
  )
}
