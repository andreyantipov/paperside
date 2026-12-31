import { sva } from "@ui/styled-system/css"

export const textFieldStyle = sva({
  slots: ["root"],
  base: {
    root: {
      flex: "auto",
      flexBasis: "1/2",
      minWidth: "0",
      minHeight: "field",
      textAlign: "end",
      color: "label.secondary",
      background: "transparent",
      outline: "none",
      _placeholder: { color: "label.tertiary" },
      _focus: { color: "label.primary" }
    }
  }
})
