import { sva } from "@ui/styled-system/css"

export const linesStyle = sva({
  slots: ["root", "line", "text"],
  base: {
    root: { display: "flex", flexDirection: "column", gap: "s", padding: "l", textStyle: "body", userSelect: "text" },
    line: { display: "flex", alignItems: "flex-start", gap: "s" },
    text: { flex: "1", minWidth: "0", overflowWrap: "anywhere" }
  },
  variants: {
    done: {
      true: { line: { color: "label.secondary" }, text: { textDecoration: "line-through" } }
    }
  }
})
