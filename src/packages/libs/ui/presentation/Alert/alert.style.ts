import { sva } from "../../styled-system/css"

export const alertStyle = sva({
  slots: ["backdrop", "content", "title", "text", "actions"],
  base: {
    backdrop: {
      position: "fixed",
      inset: "0",
      background: "dim",
      transition: "opacity 0.2s",
      "&:is([data-starting-style], [data-ending-style])": { opacity: "0" }
    },
    content: {
      layerStyle: "thickGlass",
      position: "fixed",
      inset: "0",
      height: "fit-content",
      width: "min(320px, calc(100vw - 48px))",
      margin: "auto",
      padding: "22px 14px 14px",
      borderRadius: "sheet",
      color: "label",
      outline: "none",
      transition: "opacity 0.2s, scale 0.3s token(easings.system)",
      "&:is([data-starting-style], [data-ending-style])": { opacity: "0", scale: "1.1" }
    },
    title: { textStyle: "headline", paddingInline: "8px", overflowWrap: "anywhere" },
    text: { color: "secondary", padding: "6px 8px 18px" },
    actions: { display: "grid", gridTemplateColumns: "1fr 1fr", gap: "8px" }
  }
})
