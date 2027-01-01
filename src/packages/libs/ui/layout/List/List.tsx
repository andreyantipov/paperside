/** Grouped lists, as in the settings of the iPhone. */
import { Dynamic, type JSX } from "@solidjs/web"
import { omit, Show, type ParentComponent } from "solid-js"
import { MoreIcon } from "@ui/layout/Icon/Icon.tsx"
import { Problem } from "@ui/status/Problem/Problem.tsx"
import * as Primitive from "./List.primitive.ts"
import { detailStyle, groupStyle, removableStyle, rowStyle } from "./List.style.ts"

const group = groupStyle()
const detail = detailStyle()
const removable = removableStyle()

export const Group: ParentComponent<{ title?: string; note?: string | undefined }> = (props) => (
  <section class={group.root}>
    <Show when={props.title}>
      <h2 class={group.title}>{props.title}</h2>
    </Show>
    <div class={group.rows}>{props.children}</div>
    <Show when={props.note}>
      <p class={group.note}>{props.note}</p>
    </Show>
  </section>
)

export type RowProps = {
  readonly title: string
  readonly note?: string | undefined
  readonly icon?: JSX.Element
  readonly href?: string
  readonly download?: string
  readonly onPress?: () => void
  /** Opens what else can be done with it. */
  readonly onHold?: () => void
  /** The whole row belongs to the control inside it. */
  readonly label?: boolean
  /** The control goes on below the title, over the whole width. */
  readonly wide?: boolean
  readonly color?: "label" | "blue" | "red"
  readonly error?: unknown
}

/** One line of a group. What is inside it stands at the right edge. */
export const Row: ParentComponent<RowProps> = (props) => {
  const element = () => (props.href ? "a" : props.onPress ? "button" : props.label ? "label" : "div")
  const hold = Primitive.createHold(() => props.onHold)
  const styles = () =>
    rowStyle({
      press: element() === "a" || element() === "button",
      color: props.color ?? "label",
      wide: props.wide ?? false
    })
  return (
    <div>
      <Dynamic
        component={element()}
        class={styles().root}
        href={props.href}
        download={props.download}
        draggable={props.onHold ? "false" : undefined}
        onClick={(event: MouseEvent) => hold.ends(event) || props.onPress?.()}
        {...hold.handlers}
      >
        {props.icon}
        <span data-body class={styles().body}>
          <span class={styles().title}>
            {props.title}
            <Show when={props.note}>
              <small class={styles().note}>{props.note}</small>
            </Show>
          </span>
          {props.children}
          <Show when={props.href && props.download === undefined}>
            <span class={styles().more}>
              <MoreIcon />
            </span>
          </Show>
        </span>
      </Dynamic>
      <Problem error={props.error} />
    </div>
  )
}

export const Detail = (props: { text: string }) => <span class={detail.root}>{props.text}</span>

/** A row that is pulled to the left to delete it. */
export const RemovableRow: ParentComponent<RowProps & { readonly onRemove: () => unknown }> = (props) => (
  <Primitive.Remove
    aria-label={`Delete ${props.title}`}
    onClick={() => props.onRemove()}
    render={(part, state) => (
      <div>
        <div class={removable.root}>
          <div class={removable.row}>
            <Row {...omit(props, "onRemove")} />
          </div>
          <button {...part} class={removable.remove}>
            Delete
          </button>
        </div>
        <Problem error={state.error} />
      </div>
    )}
  />
)
