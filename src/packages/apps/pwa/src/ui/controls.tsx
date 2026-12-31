/** The controls that stand at the right edge of a row. */
import { For } from "solid-js"
import { css } from "../../styled-system/css"
import { ChoiceIcon } from "./icons.tsx"

export const Switch = (props: { on: boolean; disabled: boolean; onChange: (on: boolean) => void }) => (
  <input
    type="checkbox"
    role="switch"
    // Safari answers a press on such a checkbox with a tap of the iPhone.
    ref={(element) => element.setAttribute("switch", "")}
    disabled={props.disabled}
    checked={props.on}
    onChange={(event) => props.onChange(event.currentTarget.checked)}
    class={css({
      appearance: "none",
      position: "relative",
      flex: "none",
      width: "64px",
      height: "28px",
      borderRadius: "full",
      background: "track",
      cursor: "pointer",
      transition: "background 0.3s",
      _before: {
        content: '""',
        position: "absolute",
        inset: "2px auto 2px 2px",
        width: "39px",
        borderRadius: "full",
        background: "#fff",
        boxShadow: "0 1px 4px rgb(0 0 0 / 15%)",
        transition: "translate 0.35s token(easings.system)"
      },
      _checked: { background: "green", _before: { translate: "21px 0" } }
    })}
  />
)

/** The iPhone opens its own menu for a select, so only the closed state is drawn here. */
export const Choice = (props: {
  options: ReadonlyArray<string>
  value: number
  disabled: boolean
  onChange: (value: number) => void
}) => (
  <span
    class={css({
      display: "flex",
      alignItems: "center",
      gap: "2px",
      maxWidth: "58%",
      color: "secondary",
      "& svg": { width: "16px", height: "16px", strokeWidth: "2.4", marginRight: "-3px", pointerEvents: "none" }
    })}
  >
    <select
      class={css({
        appearance: "none",
        minWidth: "0",
        minHeight: "36px",
        textAlign: "end",
        textAlignLast: "end",
        textOverflow: "ellipsis",
        cursor: "pointer",
        fieldSizing: "content"
      })}
      disabled={props.disabled}
      onChange={(event) => props.onChange(event.currentTarget.selectedIndex)}
    >
      <For each={props.options} keyed={false}>
        {(option, index) => <option selected={index === props.value}>{option()}</option>}
      </For>
    </select>
    <ChoiceIcon />
  </span>
)

export const Stepper = (props: {
  value: number
  min: number
  max: number
  step: number
  disabled: boolean
  onChange: (value: number) => void
}) => {
  const button = css({
    width: "47px",
    height: "32px",
    fontSize: "22px",
    lineHeight: "1",
    cursor: "pointer",
    _active: { background: "fill" },
    _disabled: { color: "tertiary" },
    "& + &": { borderLeft: "0.5px solid token(colors.separator)" }
  })
  return (
    <>
      <output class={css({ color: "secondary", fontVariantNumeric: "tabular-nums" })}>{props.value}</output>
      <span class={css({ display: "flex", flex: "none", borderRadius: "full", background: "fill", overflow: "hidden" })}>
        <button
          class={button}
          aria-label="Less"
          disabled={props.disabled || props.value <= props.min}
          onClick={() => props.onChange(Math.max(props.min, props.value - props.step))}
        >
          −
        </button>
        <button
          class={button}
          aria-label="More"
          disabled={props.disabled || props.value >= props.max}
          onClick={() => props.onChange(Math.min(props.max, props.value + props.step))}
        >
          +
        </button>
      </span>
    </>
  )
}

/** The text field of a row. */
export const field = css({
  flex: "1 1 50%",
  minWidth: "0",
  minHeight: "36px",
  textAlign: "end",
  color: "secondary",
  background: "transparent",
  outline: "none",
  _placeholder: { color: "tertiary" },
  _focus: { color: "label" }
})
