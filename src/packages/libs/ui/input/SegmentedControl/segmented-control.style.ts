import { sva } from "../../styled-system/css"

export const segmentedControlStyle = sva({
  slots: ["root", "indicator", "item"],
  base: {
    root: {
      position: "relative",
      display: "flex",
      height: "field",
      marginInline: "l",
      marginBottom: "l",
      padding: "xxs",
      borderRadius: "full",
      background: "fill"
    },
    indicator: {
      position: "absolute",
      top: "xxs",
      bottom: "xxs",
      left: "[var(--segmented-control-indicator-left)]",
      width: "[var(--segmented-control-indicator-width)]",
      borderRadius: "full",
      background: "segment",
      boxShadow: "[0 1px 4px rgb(0 0 0 / 12%)]",
      transition: "[left 0.35s token(easings.system), width 0.35s token(easings.system)]"
    },
    item: {
      position: "relative",
      display: "grid",
      placeItems: "center",
      flex: "1",
      textStyle: "subheadline",
      cursor: "pointer",
      "&[data-checked]": { fontWeight: "600" }
    }
  }
})
