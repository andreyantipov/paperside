import { sva } from "@ui/styled-system/css"

export const menuStyle = sva({
  slots: ["content", "item", "mark", "line"],
  base: {
    content: {
      layerStyle: "thickGlass",
      minWidth: "menu",
      padding: "s",
      borderRadius: "menu",
      color: "label.primary",
      outline: "none",
      transformOrigin: "var(--transform-origin)",
      transition: "menu",
      "&:is([data-starting-style], [data-ending-style])": { opacity: "0", pose: "menuAway" }
    },
    item: {
      display: "flex",
      alignItems: "center",
      gap: "m",
      minHeight: "touch",
      paddingInline: "m",
      borderRadius: "item",
      outline: "none",
      cursor: "pointer",
      "&[data-highlighted]": { background: "fill.control" }
    },
    mark: { marginLeft: "auto", color: "tint.blue" },
    line: { borderTop: "line", marginInline: "m", marginBlock: "s" }
  }
})
