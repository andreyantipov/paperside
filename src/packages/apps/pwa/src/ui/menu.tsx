import type { JSX } from "@solidjs/web"
import { Menu, MenuContent, MenuItem, MenuTrigger } from "@ui-sdk/solid/menu"
import { For } from "solid-js"
import { css } from "../../styled-system/css"
import { glass, roundButton } from "./glass.ts"

const content = css(glass, {
  minWidth: "250px",
  padding: "10px",
  borderRadius: "menu",
  color: "label",
  outline: "none",
  transformOrigin: "var(--transform-origin)",
  transition: "opacity 0.2s, scale 0.35s token(easings.system)",
  "&:is([data-starting-style], [data-ending-style])": { opacity: "0", scale: "0.4" }
})
const item = css({
  display: "flex",
  alignItems: "center",
  gap: "14px",
  minHeight: "44px",
  paddingInline: "12px",
  borderRadius: "18px",
  outline: "none",
  cursor: "pointer",
  "&[data-highlighted]": { background: "fill" }
})

/** A round button of the bar that opens a menu. */
export const BarMenu = (props: {
  label: string
  icon: JSX.Element
  items: ReadonlyArray<{ title: string; icon: () => JSX.Element; onSelect: () => void }>
}) => (
  <Menu>
    <MenuTrigger class={roundButton} aria-label={props.label}>
      {props.icon}
    </MenuTrigger>
    <MenuContent class={content} align="end" sideOffset={8}>
      <For each={props.items}>
        {(entry) => (
          <MenuItem class={item} onSelect={() => entry.onSelect()}>
            {entry.icon()}
            {entry.title}
          </MenuItem>
        )}
      </For>
    </MenuContent>
  </Menu>
)
