import { sva } from "@ui/styled-system/css"

export const fullPageStyle = sva({
  slots: ["root", "bar", "title", "action", "content", "note"],
  base: {
    root: {
      position: "fixed",
      inset: "0",
      display: "flex",
      flexDirection: "column",
      background: "background.card",
      paddingBottom: "home"
    },
    bar: {
      display: "grid",
      gridTemplateColumns: "bar",
      alignItems: "center",
      gap: "m",
      paddingTop: "clock",
      paddingInline: "l"
    },
    title: {
      gridColumn: "2",
      textStyle: "subheadline",
      textAlign: "center",
      color: "label.secondary",
      overflow: "hidden",
      textOverflow: "ellipsis",
      whiteSpace: "nowrap"
    },
    action: { gridColumn: "3" },
    content: { flex: "1", minHeight: "0", display: "flex", flexDirection: "column" },
    note: { textStyle: "footnote", textAlign: "center", color: "label.secondary", fontVariantNumeric: "tabular-nums" }
  }
})
