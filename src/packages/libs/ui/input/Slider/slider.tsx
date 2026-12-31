import * as Primitive from "./slider.primitive.ts"
import { sliderStyle } from "./slider.style.ts"

const styles = sliderStyle()

/** It is reported once it is let go. */
export const Slider = (props: {
  label: string
  value: number
  min: number
  max: number
  step?: number
  disabled?: boolean
  onChange: (value: number) => void
}) => (
  <Primitive.Root
    class={styles.root}
    defaultValue={props.value}
    min={props.min}
    max={props.max}
    step={props.step ?? 1}
    disabled={props.disabled ?? false}
    onValueCommit={(value) => props.onChange(value)}
  >
    <Primitive.Control class={styles.control}>
      <Primitive.Track class={styles.track}>
        <Primitive.Indicator class={styles.indicator} />
        <Primitive.Thumb class={styles.thumb} aria-label={props.label} />
      </Primitive.Track>
    </Primitive.Control>
  </Primitive.Root>
)
