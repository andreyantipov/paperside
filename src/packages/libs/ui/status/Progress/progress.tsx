import * as Primitive from "./progress.primitive.ts"
import { progressStyle } from "./progress.style.ts"

const styles = progressStyle()

/** `value` goes from 0 to 1. */
export const Progress = (props: { label: string; value: number }) => (
  <Primitive.Root class={styles.root} aria-label={props.label} value={props.value * 100}>
    <Primitive.Track class={styles.track}>
      <Primitive.Indicator class={styles.indicator} />
    </Primitive.Track>
  </Primitive.Root>
)
