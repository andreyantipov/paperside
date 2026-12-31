import { Show, type ParentComponent } from "solid-js"
import * as Primitive from "./Button.primitive.ts"
import { buttonStyle } from "./Button.style.ts"

export type ButtonProps = {
  readonly kind?: "round" | "confirm" | "large" | "small"
  readonly color?: "label" | "red"
  /** The name of a button that shows only an icon. */
  readonly label?: string
  readonly disabled?: boolean
  /** Its icon turns. */
  readonly busy?: boolean
  /** Turns the button into a link. */
  readonly href?: string
  readonly onPress?: () => unknown
}

/** It waits for the promise that `onPress` returns, and cannot be pressed again until then. */
export const Button: ParentComponent<ButtonProps> = (props) => {
  const style = () =>
    buttonStyle({
      ...(props.kind ? { kind: props.kind } : {}),
      ...(props.color ? { color: props.color } : {}),
      busy: props.busy ?? false
    }).root
  return (
    <Show
      when={props.href}
      fallback={
        <Primitive.Root
          class={style()}
          aria-label={props.label}
          aria-busy={props.busy ? "true" : undefined}
          disabled={props.disabled ?? false}
          type="button"
          onClick={() => props.onPress?.()}
        >
          {props.children}
        </Primitive.Root>
      }
    >
      {(href) => (
        <a class={style()} href={href()} aria-label={props.label}>
          {props.children}
        </a>
      )}
    </Show>
  )
}
