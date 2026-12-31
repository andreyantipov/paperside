import { For } from "solid-js"
import * as Primitive from "./segmented-control.primitive.ts"
import { segmentedControlStyle } from "./segmented-control.style.ts"

const styles = segmentedControlStyle()

/** One choice out of a few that all fit in a line. */
export const SegmentedControl = (props: {
  label: string
  options: ReadonlyArray<string>
  value: string
  onChange: (value: string) => void
}) => (
  <Primitive.Root
    class={styles.root}
    aria-label={props.label}
    value={props.value}
    onValueChange={(value) => value !== null && props.onChange(value)}
  >
    <Primitive.Indicator class={styles.indicator} />
    <For each={props.options}>
      {(option) => (
        <Primitive.Item class={styles.item} value={option}>
          {option}
        </Primitive.Item>
      )}
    </For>
  </Primitive.Root>
)
