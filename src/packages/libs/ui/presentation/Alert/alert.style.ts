import { sva } from "../../styled-system/css"

export const alertStyle = sva({
  slots: ["backdrop", "content", "title", "text", "actions"],
  base: {
    backdrop: {
      position: "fixed",
      inset: "0",
      background: "dim",
      transition: "[opacity 0.2s]",
      "&:is([data-starting-style], [data-ending-style])": { opacity: "0" }
    },
    content: {
      layerStyle: "thickGlass",
      position: "fixed",
      inset: "0",
      height: "[fit-content]",
      width: "[min(320px, calc(100vw - 48px))]",
      margin: "auto",
      padding: "l",
      paddingTop: "xl",
      borderRadius: "sheet",
      color: "label",
      outline: "none",
      transition: "[opacity 0.2s, scale 0.3s token(easings.system)]",
      "&:is([data-starting-style], [data-ending-style])": { opacity: "0", scale: "[1.1]" }
    },
    title: { textStyle: "headline", paddingInline: "s", overflowWrap: "anywhere" },
    text: { color: "secondary", paddingInline: "s", paddingTop: "xs", paddingBottom: "l" },
    actions: { display: "grid", gridTemplateColumns: "[1fr 1fr]", gap: "s" }
  }
})
