import { Show, type ParentComponent } from "solid-js"
import * as Primitive from "./button.primitive.ts"
import { buttonStyle } from "./button.style.ts"

export interface ButtonProps {
  readonly kind?: "round" | "confirm" | "large" | "small"
  readonly color?: "label" | "red"
  /** The name of a button that shows only an icon. */
  readonly label?: string
  readonly disabled?: boolean
  /** Sends the form with this id. */
  readonly submits?: string
  /** Turns the button into a link. */
  readonly href?: string
  readonly onPress?: () => unknown
}

/** It waits for the promise that `onPress` returns, and cannot be pressed again until then. */
export const Button: ParentComponent<ButtonProps> = (props) => {
  const style = () =>
    buttonStyle({ ...(props.kind ? { kind: props.kind } : {}), ...(props.color ? { color: props.color } : {}) }).root
  return (
    <Show
      when={props.href}
      fallback={
        <Primitive.Root
          class={style()}
          aria-label={props.label}
          disabled={props.disabled ?? false}
          type={props.submits ? "submit" : "button"}
          form={props.submits}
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
