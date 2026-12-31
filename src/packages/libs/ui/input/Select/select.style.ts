import { sva } from "../../styled-system/css"

export const selectStyle = sva({
  slots: ["root", "field"],
  base: {
    root: {
      display: "flex",
      alignItems: "center",
      gap: "2px",
      maxWidth: "58%",
      color: "secondary",
      "& svg": { width: "16px", height: "16px", strokeWidth: "2.4", marginRight: "-3px", pointerEvents: "none" }
    },
    field: {
      appearance: "none",
      minWidth: "0",
      minHeight: "36px",
      textAlign: "end",
      textAlignLast: "end",
      textOverflow: "ellipsis",
      cursor: "pointer",
      fieldSizing: "content"
    }
  }
})
