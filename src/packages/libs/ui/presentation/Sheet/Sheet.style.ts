import { sva } from "@ui/styled-system/css"

export const sheetStyle = sva({
  slots: ["backdrop", "content", "grip", "bar", "title"],
  base: {
    backdrop: { position: "fixed", inset: "0", background: "background.dim" },
    content: {
      layerStyle: "sheet",
      width: "sheet.width",
      maxWidth: "sheet.maxWidth",
      marginInline: "auto",
      marginBottom: "s",
      overflowY: "auto",
      borderRadius: "sheet",
      color: "label.primary",
      outline: "none"
    },
    grip: {
      width: "grip.width",
      height: "grip.height",
      marginInline: "auto",
      marginTop: "s",
      borderRadius: "full",
      background: "label.tertiary"
    },
    bar: {
      display: "grid",
      gridTemplateColumns: "smallBar",
      alignItems: "center",
      gap: "m",
      paddingInline: "l",
      paddingTop: "xs",
      paddingBottom: "l"
    },
    title: {
      textStyle: "headline",
      textAlign: "center",
      overflow: "hidden",
      textOverflow: "ellipsis",
      whiteSpace: "nowrap"
    }
  }
})
