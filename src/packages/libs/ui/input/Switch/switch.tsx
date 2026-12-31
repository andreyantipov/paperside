import * as Primitive from "./switch.primitive.ts"
import { switchStyle } from "./switch.style.ts"

const styles = switchStyle()

export const Switch = (props: { on: boolean; disabled?: boolean; onChange: (on: boolean) => void }) => (
  <Primitive.Root
    class={styles.root}
    checked={props.on}
    disabled={props.disabled ?? false}
    onCheckedChange={(on) => props.onChange(on)}
  >
    <Primitive.Thumb class={styles.thumb} />
  </Primitive.Root>
)
