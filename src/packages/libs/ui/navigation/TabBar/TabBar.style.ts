import { sva } from "@ui/styled-system/css"

export const tabBarStyle = sva({
  slots: ["root", "tab"],
  base: {
    root: {
      layerStyle: "glass",
      position: "fixed",
      zIndex: "3",
      bottom: "floating",
      insetInline: "0",
      width: "fit",
      marginInline: "auto",
      display: "flex",
      height: "tabBar",
      padding: "xs",
      borderRadius: "full",
      // It stays in place while the pages slide.
      viewTransitionName: "tabs"
    },
    tab: {
      display: "flex",
      flexDirection: "column",
      alignItems: "center",
      justifyContent: "center",
      gap: "xxs",
      width: "tab",
      height: "full",
      borderRadius: "full",
      textStyle: "tab",
      transition: "tab",
      "& svg": { width: "iconL", height: "iconL" },
      "&[data-current]": { color: "tint.blue", background: "fill.control" }
    }
  }
})
