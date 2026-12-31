import { sva } from "@ui/styled-system/css"

export const disclosureStyle = sva({
  slots: ["trigger", "title", "arrow", "panel"],
  base: {
    trigger: {
      display: "block",
      width: "full",
      paddingInline: "l",
      textAlign: "start",
      cursor: "pointer",
      "&:active": { background: "background.pressed" },
      // The group cuts off what is outside of the row.
      _focusVisible: { outlineOffset: "inside", borderRadius: "group" },
      "&[data-open] [data-arrow]": { pose: "opened" }
    },
    title: { display: "flex", alignItems: "center", justifyContent: "space-between", minHeight: "row" },
    arrow: { color: "tint.blue", transition: "turn", "& svg": { width: "iconM", strokeWidth: "bold" } },
    panel: {
      overflow: "hidden",
      height: "[var(--collapsible-panel-height)]",
      transition: "unfold",
      "& > :first-child [data-body]": { borderTop: "line" }
    }
  }
})
