import { sva } from "@ui/styled-system/css"

export const sheetStyle = sva({
  slots: ["backdrop", "content", "grip", "bar", "title"],
  base: {
    backdrop: { position: "fixed", inset: "0", background: "background.dim" },
    content: {
      width: "sheet.width",
      maxWidth: "sheet.maxWidth",
      maxHeight: "sheet.maxHeight",
      marginInline: "auto",
      marginBottom: "s",
      overflowY: "auto",
      borderRadius: "sheet",
      color: "label.primary",
      background: "background.sheet",
      boxShadow: "glass",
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
      gridTemplateColumns: "bar",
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
