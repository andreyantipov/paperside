import { sva } from "../../styled-system/css"

export const sheetStyle = sva({
  slots: ["backdrop", "content", "grip", "bar", "title"],
  base: {
    backdrop: { position: "fixed", inset: "0", background: "dim" },
    content: {
      width: "[calc(100% - 2 * token(spacing.s))]",
      maxWidth: "[40rem]",
      maxHeight: "[calc(100dvh - env(safe-area-inset-top) - token(spacing.xl))]",
      marginInline: "auto",
      marginBottom: "s",
      overflowY: "auto",
      borderRadius: "sheet",
      color: "label",
      background: "sheet",
      boxShadow: "glass",
      outline: "none"
    },
    grip: { width: "[36px]", height: "[5px]", marginInline: "auto", marginTop: "s", borderRadius: "full", background: "tertiary" },
    bar: {
      display: "grid",
      gridTemplateColumns: "[token(sizes.touch) minmax(0, 1fr) token(sizes.touch)]",
      alignItems: "center",
      gap: "m",
      paddingInline: "l", paddingTop: "xs", paddingBottom: "l"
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
