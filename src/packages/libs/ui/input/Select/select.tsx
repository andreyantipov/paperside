import { For } from "solid-js"
import { ChoiceIcon } from "../../layout/Icon/icon.tsx"
import { selectStyle } from "./select.style.ts"

const styles = selectStyle()

/** A plain select has no primitive: the iPhone opens its own menu for it. */
export const Select = (props: {
  options: ReadonlyArray<string>
  value: number
  disabled?: boolean
  onChange: (value: number) => void
}) => (
  <span class={styles.root}>
    <select
      class={styles.field}
      disabled={props.disabled ?? false}
      onChange={(event) => props.onChange(event.currentTarget.selectedIndex)}
    >
      <For each={props.options} keyed={false}>
        {(option, index) => <option selected={index === props.value}>{option()}</option>}
      </For>
    </select>
    <ChoiceIcon />
  </span>
)
