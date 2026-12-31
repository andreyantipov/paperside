import { sva } from "../../styled-system/css"

export const menuStyle = sva({
  slots: ["content", "item"],
  base: {
    content: {
      layerStyle: "thickGlass",
      minWidth: "250px",
      padding: "10px",
      borderRadius: "menu",
      color: "label",
      outline: "none",
      transformOrigin: "var(--transform-origin)",
      transition: "opacity 0.2s, scale 0.35s token(easings.system)",
      "&:is([data-starting-style], [data-ending-style])": { opacity: "0", scale: "0.4" }
    },
    item: {
      display: "flex",
      alignItems: "center",
      gap: "14px",
      minHeight: "44px",
      paddingInline: "12px",
      borderRadius: "18px",
      outline: "none",
      cursor: "pointer",
      "&[data-highlighted]": { background: "fill" }
    }
  }
})
