import { sva } from "../../styled-system/css"

const button = {
  width: "[47px]",
  height: "[32px]",
  fontSize: "22px",
  lineHeight: "1",
  background: "fill",
  cursor: "pointer",
  "&:active": { background: "track" },
  "&[data-disabled]": { color: "tertiary" }
} as const

export const stepperStyle = sva({
  slots: ["root", "value", "less", "more"],
  base: {
    root: { display: "flex", alignItems: "center", flex: "none" },
    value: {
      width: "[56px]",
      minHeight: "field",
      marginRight: "m",
      textAlign: "end",
      color: "secondary",
      background: "transparent",
      outline: "none",
      fontVariantNumeric: "tabular-nums",
      _focus: { color: "label" }
    },
    less: { ...button, borderLeftRadius: "full", borderRight: "0.5px solid token(colors.separator)" },
    more: { ...button, borderRightRadius: "full" }
  }
})
