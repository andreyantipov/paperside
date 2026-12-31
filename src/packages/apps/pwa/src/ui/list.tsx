/** Grouped lists, as in the settings of the iPhone. */
import { Dynamic, type JSX } from "@solidjs/web"
import { Show, type ParentComponent } from "solid-js"
import { css, cva } from "../../styled-system/css"
import { MoreIcon } from "./icons.tsx"

const group = css({
  borderRadius: "group",
  background: "card",
  overflow: "hidden",
  "[role=dialog] &": { background: "sheetCard" },
  // A line between two rows starts where the text does.
  "& > :not(:first-child) [data-body]": { borderTop: "0.5px solid token(colors.separator)" }
})

export const Group: ParentComponent<{ title?: string; note?: string }> = (props) => (
  <section class={css({ marginInline: "16px", marginBottom: "28px" })}>
    <Show when={props.title}>
      <h2 class={css({ textStyle: "headline", color: "secondary", padding: "0 16px 8px" })}>{props.title}</h2>
    </Show>
    <div class={group}>{props.children}</div>
    <Show when={props.note}>
      <p class={css({ textStyle: "footnote", color: "secondary", padding: "8px 16px 0" })}>{props.note}</p>
    </Show>
  </section>
)

const row = cva({
  base: {
    display: "flex",
    alignItems: "center",
    gap: "14px",
    width: "100%",
    paddingLeft: "16px",
    textAlign: "start"
  },
  variants: {
    press: { true: { cursor: "pointer", _active: { background: "pressed" }, _disabled: { opacity: "0.4" } } },
    color: { label: {}, blue: { color: "blue" }, red: { color: "red" } }
  }
})
const body = css({
  display: "flex",
  alignItems: "center",
  flex: "1",
  gap: "12px",
  minWidth: "0",
  minHeight: "52px",
  paddingBlock: "8px",
  paddingRight: "16px"
})

export interface RowProps {
  readonly title: string
  readonly note?: string | undefined
  readonly icon?: JSX.Element
  readonly href?: string
  readonly download?: string
  readonly onClick?: () => void
  readonly disabled?: boolean
  /** The whole row belongs to the control inside it. */
  readonly label?: boolean
  readonly color?: "label" | "blue" | "red"
  readonly error?: string
}

/** One line of a group. What is inside it stands at the right edge. */
export const Row: ParentComponent<RowProps> = (props) => {
  const element = () => (props.href ? "a" : props.onClick ? "button" : props.label ? "label" : "div")
  return (
    <div>
      <Dynamic
        component={element()}
        class={row({ press: element() === "a" || element() === "button", color: props.color ?? "label" })}
        href={props.href}
        download={props.download}
        onClick={props.onClick}
        disabled={props.disabled}
      >
        {props.icon}
        <span data-body class={body}>
          <span class={css({ flex: "1 1 40%", minWidth: "0", overflowWrap: "anywhere" })}>
            {props.title}
            <Show when={props.note}>
              <small class={css({ display: "block", textStyle: "footnote", color: "secondary" })}>{props.note}</small>
            </Show>
          </span>
          {props.children}
          <Show when={props.href && props.download === undefined}>
            <span class={css({ color: "tertiary", marginRight: "-6px", "& svg": { width: "18px", strokeWidth: "2.6" } })}>
              <MoreIcon />
            </span>
          </Show>
        </span>
      </Dynamic>
      <Problem text={props.error ?? ""} />
    </div>
  )
}

export const Detail = (props: { text: string }) => (
  <span class={css({ color: "secondary", whiteSpace: "nowrap" })}>{props.text}</span>
)

export const Problem = (props: { text: string }) => (
  <Show when={props.text}>
    <p role="alert" class={css({ textStyle: "footnote", color: "red", padding: "0 16px 10px" })}>
      {props.text}
    </p>
  </Show>
)

/** A row that is pulled to the left to delete it. */
export const RemovableRow = (props: RowProps & { onRemove: () => void }) => (
  <div
    class={css({
      display: "flex",
      overflowX: "auto",
      scrollSnapType: "x mandatory",
      overscrollBehaviorX: "contain",
      scrollbarWidth: "none"
    })}
  >
    <div class={css({ flex: "none", width: "100%", scrollSnapAlign: "start" })}>
      <Row {...props} />
    </div>
    <button
      class={css({ flex: "none", paddingInline: "22px", color: "#fff", background: "red", cursor: "pointer", scrollSnapAlign: "end" })}
      disabled={props.disabled}
      onClick={() => props.onRemove()}
    >
      Delete
    </button>
  </div>
)
