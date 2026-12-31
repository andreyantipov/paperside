import { sva } from "@ui/styled-system/css"

export const fullPageStyle = sva({
  slots: ["root", "bar", "title", "action", "content", "note"],
  base: {
    root: {
      position: "fixed",
      inset: "0",
      zIndex: "4",
      overflow: "hidden",
      display: "flex",
      flexDirection: "column",
      background: "background.card",
      paddingBottom: "home",
      // It opens out of the cover of the book, see `theme/ios/page.ts`.
      viewTransitionName: "book",
      // The light that runs over it as it opens.
      _after: {
        content: '""',
        position: "absolute",
        inset: "0",
        layerStyle: "sheen",
        animation: "sheen",
        pointerEvents: "none"
      }
    },
    bar: {
      // The shadow of its buttons falls on the page.
      position: "relative",
      zIndex: "1",
      display: "grid",
      gridTemplateColumns: "smallBar",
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
