import type { JSX } from "@solidjs/web"
import { For } from "solid-js"
import { buttonStyle } from "../Button/button.style.ts"
import * as Primitive from "./menu.primitive.ts"
import { menuStyle } from "./menu.style.ts"

const styles = menuStyle()
const trigger = buttonStyle({ kind: "round" })

/** A round button that opens a menu. */
export const Menu = (props: {
  label: string
  icon: JSX.Element
  items: ReadonlyArray<{ title: string; icon: () => JSX.Element; onSelect: () => void }>
}) => (
  <Primitive.Root>
    <Primitive.Trigger class={trigger.root} aria-label={props.label}>
      {props.icon}
    </Primitive.Trigger>
    <Primitive.Content class={styles.content} align="end" sideOffset={8}>
      <For each={props.items}>
        {(item) => (
          <Primitive.Item class={styles.item} onSelect={() => item.onSelect()}>
            {item.icon()}
            {item.title}
          </Primitive.Item>
        )}
      </For>
    </Primitive.Content>
  </Primitive.Root>
)
