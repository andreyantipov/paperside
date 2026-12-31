import { sva } from "../../styled-system/css"

export const disclosureStyle = sva({
  slots: ["trigger", "title", "arrow", "panel"],
  base: {
    trigger: {
      display: "block",
      width: "full",
      paddingInline: "l",
      textAlign: "start",
      cursor: "pointer",
      "&:active": { background: "pressed" },
      // The group cuts off what is outside of the row.
      _focusVisible: { outlineOffset: "[-3px]", borderRadius: "group" },
      "&[data-open] [data-arrow]": { rotate: "[90deg]" }
    },
    title: { display: "flex", alignItems: "center", justifyContent: "space-between", minHeight: "row" },
    arrow: { color: "blue", transition: "[rotate 0.3s token(easings.system)]", "& svg": { width: "iconM", strokeWidth: "2.6" } },
    panel: {
      overflow: "hidden",
      height: "[var(--collapsible-panel-height)]",
      transition: "[height 0.35s token(easings.system)]",
      "& > :first-child [data-body]": { borderTop: "0.5px solid token(colors.separator)" }
    }
  }
})
