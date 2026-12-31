import type { JSX } from "@solidjs/web"
import { For } from "solid-js"
import { buttonStyle } from "@ui/actions/Button/Button.style.ts"
import { DoneIcon } from "@ui/layout/Icon/Icon.tsx"
import * as Primitive from "./Menu.primitive.ts"
import { menuStyle } from "./Menu.style.ts"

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

/** A round button that opens a menu in which one choice is marked. */
export const ChoiceMenu = (props: {
  label: string
  icon: JSX.Element
  choices: ReadonlyArray<{ value: string; title: string; icon: () => JSX.Element }>
  value: string
  onChange: (value: string) => void
}) => (
  <Primitive.Root>
    <Primitive.Trigger class={trigger.root} aria-label={props.label}>
      {props.icon}
    </Primitive.Trigger>
    <Primitive.Content class={styles.content} align="end" sideOffset={8}>
      <Primitive.Choices aria-label={props.label} value={props.value} onValueChange={(value) => props.onChange(value)}>
        <For each={props.choices}>
          {(choice) => (
            <Primitive.Choice class={styles.item} value={choice.value} closeOnSelect>
              {choice.icon()}
              {choice.title}
              <Primitive.Mark class={styles.mark}>
                <DoneIcon />
              </Primitive.Mark>
            </Primitive.Choice>
          )}
        </For>
      </Primitive.Choices>
    </Primitive.Content>
  </Primitive.Root>
)
