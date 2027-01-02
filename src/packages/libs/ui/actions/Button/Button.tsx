import { Show, type ParentComponent } from "solid-js"
import { Ring } from "@ui/status/Ring/Ring.tsx"
import * as Primitive from "./Button.primitive.ts"
import { buttonStyle } from "./Button.style.ts"

export type ButtonProps = {
  readonly kind?: "round" | "confirm" | "large" | "small" | "prominent" | "plain"
  readonly color?: "label" | "red"
  /** The name of a button that shows only an icon. */
  readonly label?: string
  readonly disabled?: boolean
  /** Its icon turns. */
  readonly busy?: boolean
  /** How much is done, from 0 to 1. A ring around it shows that, and its icon stands still. */
  readonly progress?: number | undefined
  /** A green light at its corner: what it stands for works. */
  readonly on?: boolean
  /** More than its name says, for somebody who cannot see the light. */
  readonly state?: string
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
      busy: (props.busy ?? false) && props.progress === undefined,
      on: props.on ?? false
    }).root
  return (
    <Show
      when={props.href}
      fallback={
        <Primitive.Root
          class={style()}
          aria-label={props.label}
          aria-description={props.state}
          aria-busy={props.busy ? "true" : undefined}
          disabled={props.disabled ?? false}
          type="button"
          onClick={() => props.onPress?.()}
        >
          {props.children}
          <Show when={props.progress !== undefined}>
            <Ring value={props.progress ?? 0} around />
          </Show>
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
