import { sva } from "@ui/styled-system/css"

export const selectStyle = sva({
  slots: ["root", "field"],
  base: {
    root: {
      display: "flex",
      alignItems: "center",
      gap: "xxs",
      maxWidth: "choice",
      color: "label.secondary",
      "& svg": { width: "iconS", height: "iconS", strokeWidth: "semibold", marginRight: "-xs", pointerEvents: "none" }
    },
    field: {
      appearance: "none",
      minWidth: "0",
      minHeight: "field",
      textAlign: "end",
      textAlignLast: "end",
      textOverflow: "ellipsis",
      cursor: "pointer",
      fieldSizing: "content"
    }
  }
})
