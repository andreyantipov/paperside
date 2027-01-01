import { createSignal } from "solid-js"
import * as Primitive from "./Slider.primitive.ts"
import { sliderStyle } from "./Slider.style.ts"

const styles = sliderStyle()

/** A number and a line to drag it on. It is reported once it is let go. In a `wide` row the line has all the width. */
export const Slider = (props: {
  label: string
  value: number
  min: number
  max: number
  step?: number
  disabled?: boolean
  onChange: (value: number) => void
}) => {
  /** Where the finger is, which counts for more than what comes from outside. */
  const [held, setHeld] = createSignal<number>()
  return (
    <Primitive.Root
      class={styles.root}
      value={held() ?? props.value}
      min={props.min}
      max={props.max}
      step={props.step ?? 1}
      disabled={props.disabled ?? false}
      onValueChange={(value) => setHeld(value)}
      onValueCommit={(value) => {
        props.onChange(value)
        setHeld(undefined)
      }}
    >
      <Primitive.Value class={styles.value} />
      <Primitive.Control class={styles.control}>
        <Primitive.Track class={styles.track}>
          <Primitive.Indicator class={styles.indicator} />
          <Primitive.Thumb class={styles.thumb} aria-label={props.label} />
        </Primitive.Track>
      </Primitive.Control>
    </Primitive.Root>
  )
}
