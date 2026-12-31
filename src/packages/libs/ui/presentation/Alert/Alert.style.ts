import { sva } from "@ui/styled-system/css"

export const alertStyle = sva({
  slots: ["backdrop", "content", "title", "text", "actions"],
  base: {
    backdrop: {
      position: "fixed",
      inset: "0",
      background: "background.dim",
      transition: "fade",
      "&:is([data-starting-style], [data-ending-style])": { opacity: "0" }
    },
    content: {
      layerStyle: "thickGlass",
      position: "fixed",
      inset: "0",
      height: "fit",
      width: "alert",
      margin: "auto",
      padding: "l",
      paddingTop: "xl",
      borderRadius: "sheet",
      color: "label.primary",
      outline: "none",
      transition: "alert",
      "&:is([data-starting-style], [data-ending-style])": { opacity: "0", pose: "alertAway" }
    },
    title: { textStyle: "headline", paddingInline: "s", overflowWrap: "anywhere" },
    text: { color: "label.secondary", paddingInline: "s", paddingTop: "xs", paddingBottom: "l" },
    actions: { display: "grid", gridTemplateColumns: "halves", gap: "s" }
  }
})
