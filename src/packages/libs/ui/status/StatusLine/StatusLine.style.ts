import { sva } from "@ui/styled-system/css"

export const statusLineStyle = sva({
  slots: ["root", "dot", "action"],
  base: {
    root: {
      display: "flex",
      alignItems: "center",
      gap: "s",
      width: "full",
      minHeight: "touch",
      textStyle: "subheadline",
      color: "label.secondary",
      "&:is(button):active": { opacity: "pressed" }
    },
    dot: { flex: "none", width: "dot", height: "dot", borderRadius: "full", background: "tint.gray" },
    action: { color: "tint.blue", marginLeft: "auto" }
  },
  variants: { on: { true: { dot: { background: "tint.green" } } } }
})
