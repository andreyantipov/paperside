import { sva } from "@ui/styled-system/css"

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
      color: "label.secondary",
      background: "fill.control",
      "& svg": { width: "iconM", strokeWidth: "medium" }
    },
    field: {
      flex: "1",
      minWidth: "0",
      height: "full",
      color: "label.primary",
      background: "transparent",
      outline: "none",
      _placeholder: { color: "label.secondary" }
    }
  }
})
