import { sva } from "../../styled-system/css"

export const tabBarStyle = sva({
  slots: ["root", "tab"],
  base: {
    root: {
      layerStyle: "glass",
      position: "fixed",
      zIndex: "3",
      bottom: "[max(env(safe-area-inset-bottom), token(spacing.xl))]",
      left: "[50%]",
      translate: "[-50% 0]",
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
      width: "[104px]",
      height: "full",
      borderRadius: "full",
      textStyle: "tab",
      transition: "[background 0.3s, color 0.2s]",
      "& svg": { width: "iconL", height: "iconL" },
      "&[data-current]": { color: "blue", background: "fill" }
    }
  }
})
