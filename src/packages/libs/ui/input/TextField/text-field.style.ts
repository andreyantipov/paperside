import { sva } from "../../styled-system/css"

export const textFieldStyle = sva({
  slots: ["root"],
  base: {
    root: {
      flex: "[1 1 50%]",
      minWidth: "0",
      minHeight: "field",
      textAlign: "end",
      color: "secondary",
      background: "transparent",
      outline: "none",
      _placeholder: { color: "tertiary" },
      _focus: { color: "label" }
    }
  }
})
