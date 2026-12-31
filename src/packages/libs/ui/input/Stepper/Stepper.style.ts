import { sva } from "@ui/styled-system/css"

const button = {
  width: "stepper.width",
  height: "stepper.height",
  textStyle: "stepper",
  background: "fill.control",
  cursor: "pointer",
  "&:active": { background: "fill.track" },
  "&[data-disabled]": { color: "label.tertiary" }
} as const

export const stepperStyle = sva({
  slots: ["root", "value", "less", "more"],
  base: {
    root: { display: "flex", alignItems: "center", flex: "none" },
    value: {
      width: "stepper.value",
      minHeight: "field",
      marginRight: "m",
      textAlign: "end",
      color: "label.secondary",
      background: "transparent",
      outline: "none",
      fontVariantNumeric: "tabular-nums",
      _focus: { color: "label.primary" }
    },
    less: { ...button, borderLeftRadius: "full", borderRight: "line" },
    more: { ...button, borderRightRadius: "full" }
  }
})
