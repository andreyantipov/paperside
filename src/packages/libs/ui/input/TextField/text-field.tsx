import * as Primitive from "./text-field.primitive.ts"
import { textFieldStyle } from "./text-field.style.ts"

const styles = textFieldStyle()

/** The text at the right edge of a row. It is reported when the writing ends. */
export const TextField = (props: {
  name?: string
  type?: "text" | "password" | "url"
  value: string
  placeholder: string
  required?: boolean
  onChange?: (value: string) => void
}) => (
  <Primitive.Root
    class={styles.root}
    name={props.name}
    type={props.type ?? "text"}
    defaultValue={props.value}
    placeholder={props.placeholder}
    required={props.required ?? false}
    autocomplete="off"
    autocapitalize="none"
    onChange={(event) => props.onChange?.(event.currentTarget.value)}
  />
)
