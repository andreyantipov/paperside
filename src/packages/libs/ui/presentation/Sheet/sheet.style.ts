import { sva } from "../../styled-system/css"

export const sheetStyle = sva({
  slots: ["backdrop", "content", "grip", "bar", "title"],
  base: {
    backdrop: { position: "fixed", inset: "0", background: "dim" },
    content: {
      width: "calc(100% - 16px)",
      maxWidth: "40rem",
      maxHeight: "calc(100dvh - env(safe-area-inset-top) - 24px)",
      margin: "0 auto 8px",
      overflowY: "auto",
      borderRadius: "sheet",
      color: "label",
      background: "sheet",
      boxShadow: "glass",
      outline: "none"
    },
    grip: { width: "36px", height: "5px", margin: "6px auto 0", borderRadius: "full", background: "tertiary" },
    bar: {
      display: "grid",
      gridTemplateColumns: "44px minmax(0, 1fr) 44px",
      alignItems: "center",
      gap: "12px",
      padding: "6px 16px 18px"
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
