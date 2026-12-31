import { sva } from "../../styled-system/css"

export const selectStyle = sva({
  slots: ["root", "field"],
  base: {
    root: {
      display: "flex",
      alignItems: "center",
      gap: "xxs",
      maxWidth: "[58%]",
      color: "secondary",
      "& svg": { width: "iconS", height: "iconS", strokeWidth: "2.4", marginRight: "-xs", pointerEvents: "none" }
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
