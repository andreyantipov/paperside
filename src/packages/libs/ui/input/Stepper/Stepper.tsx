import * as Primitive from "./Stepper.primitive.ts"
import { stepperStyle } from "./Stepper.style.ts"

const styles = stepperStyle()

/** A number with buttons that repeat while they are held. It is reported once it is let go. */
export const Stepper = (props: {
  label: string
  value: number
  min: number
  max: number
  step: number
  disabled?: boolean
  onChange: (value: number) => void
}) => (
  <Primitive.Root
    defaultValue={props.value}
    min={props.min}
    max={props.max}
    step={props.step}
    disabled={props.disabled ?? false}
    onValueCommit={(value) => value !== null && props.onChange(value)}
  >
    <Primitive.Group class={styles.root}>
      <Primitive.Control class={styles.value} aria-label={props.label} />
      <Primitive.Decrement class={styles.less} aria-label="Less">
        −
      </Primitive.Decrement>
      <Primitive.Increment class={styles.more} aria-label="More">
        +
      </Primitive.Increment>
    </Primitive.Group>
  </Primitive.Root>
)
