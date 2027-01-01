import type { JSX } from "@solidjs/web"
import { For, Show } from "solid-js"
import { buttonStyle } from "@ui/actions/Button/Button.style.ts"
import { DoneIcon } from "@ui/layout/Icon/Icon.tsx"
import * as Primitive from "./Menu.primitive.ts"
import { menuStyle } from "./Menu.style.ts"

const styles = menuStyle()
const trigger = buttonStyle({ kind: "round" })

type Item = { readonly title: string; readonly icon: () => JSX.Element }

/** A round button that opens a menu. If there are choices, one of them is marked, and the rest comes below them. */
export const Menu = (props: {
  label: string
  icon: JSX.Element
  choices?: {
    readonly all: ReadonlyArray<Item & { readonly value: string }>
    readonly value: string
    readonly onChange: (value: string) => void
  }
  items: ReadonlyArray<Item & { readonly onSelect: () => void }>
}) => (
  <Primitive.Root>
    <Primitive.Trigger class={trigger.root} aria-label={props.label}>
      {props.icon}
    </Primitive.Trigger>
    <Primitive.Content class={styles.content} align="end" sideOffset={8}>
      <Show when={props.choices}>
        {(choices) => (
          <>
            <Primitive.Choices
              aria-label={props.label}
              value={choices().value}
              onValueChange={(value) => choices().onChange(value)}
            >
              <For each={choices().all}>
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
            <Show when={props.items.length > 0}>
              <Primitive.Line class={styles.line} />
            </Show>
          </>
        )}
      </Show>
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
