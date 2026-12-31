import { sva } from "../../styled-system/css"

export const searchFieldStyle = sva({
  slots: ["root", "field"],
  base: {
    root: {
      display: "flex",
      alignItems: "center",
      gap: "s",
      height: "touch",
      marginInline: "l",
      marginBottom: "l",
      paddingInline: "l",
      borderRadius: "full",
      color: "secondary",
      background: "fill",
      "& svg": { width: "iconM", strokeWidth: "2.2" }
    },
    field: {
      flex: "1",
      minWidth: "0",
      height: "full",
      color: "label",
      background: "transparent",
      outline: "none",
      _placeholder: { color: "secondary" }
    }
  }
})
