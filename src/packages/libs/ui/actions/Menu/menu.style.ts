import { sva } from "../../styled-system/css"

export const menuStyle = sva({
  slots: ["content", "item"],
  base: {
    content: {
      layerStyle: "thickGlass",
      minWidth: "[248px]",
      padding: "s",
      borderRadius: "menu",
      color: "label",
      outline: "none",
      transformOrigin: "[var(--transform-origin)]",
      transition: "[opacity 0.2s, scale 0.35s token(easings.system)]",
      "&:is([data-starting-style], [data-ending-style])": { opacity: "0", scale: "[0.4]" }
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
      "&[data-highlighted]": { background: "fill" }
    }
  }
})
