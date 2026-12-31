import { sva } from "../../styled-system/css"

export const searchFieldStyle = sva({
  slots: ["root", "field"],
  base: {
    root: {
      display: "flex",
      alignItems: "center",
      gap: "8px",
      height: "44px",
      margin: "0 16px 16px",
      paddingInline: "14px",
      borderRadius: "full",
      color: "secondary",
      background: "fill",
      "& svg": { width: "20px", strokeWidth: "2.2" }
    },
    field: {
      flex: "1",
      minWidth: "0",
      height: "100%",
      color: "label",
      background: "transparent",
      outline: "none",
      _placeholder: { color: "secondary" }
    }
  }
})
