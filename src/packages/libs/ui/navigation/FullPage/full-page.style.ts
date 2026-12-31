import { sva } from "../../styled-system/css"

export const fullPageStyle = sva({
  slots: ["root", "bar", "title", "action", "content", "note"],
  base: {
    root: {
      position: "fixed",
      inset: "0",
      display: "flex",
      flexDirection: "column",
      background: "card",
      paddingBottom: "[max(env(safe-area-inset-bottom), token(spacing.l))]"
    },
    bar: {
      display: "grid",
      gridTemplateColumns: "[token(sizes.touch) minmax(0, 1fr) token(sizes.touch)]",
      alignItems: "center",
      gap: "m",
      paddingTop: "[calc(env(safe-area-inset-top) + token(spacing.s))]",
      paddingInline: "l"
    },
    title: {
      gridColumn: "2",
      textStyle: "subheadline",
      textAlign: "center",
      color: "secondary",
      overflow: "hidden",
      textOverflow: "ellipsis",
      whiteSpace: "nowrap"
    },
    action: { gridColumn: "3" },
    content: { flex: "1", minHeight: "0" },
    note: { textStyle: "footnote", textAlign: "center", color: "secondary", fontVariantNumeric: "tabular-nums" }
  }
})
