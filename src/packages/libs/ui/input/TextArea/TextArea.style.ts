import { sva } from "@ui/styled-system/css"

export const textAreaStyle = sva({
  slots: ["root"],
  base: {
    root: {
      display: "block",
      width: "full",
      minHeight: "textArea",
      padding: "l",
      textStyle: "body",
      color: "label.primary",
      background: "transparent",
      outline: "none",
      // The line is not seen, but it still counts.
      _focusVisible: { outlineOffset: "inside" },
      resize: "none",
      _placeholder: { color: "label.tertiary" }
    }
  }
})
