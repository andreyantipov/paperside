import { sva } from "@ui/styled-system/css"

export const tabBarStyle = sva({
  slots: ["root", "lens", "tab", "dot"],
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
      touchAction: "none",
      transition: "press",
      "&[data-held]": { pose: "held" },
      // It stays in place while the pages slide.
      viewTransitionName: "tabs",
      // A book lies over it, as over the rest of the page.
      "html:is([data-turn=open], [data-turn=close]) &": { viewTransitionName: "none" }
    },
    lens: {
      layerStyle: "lens",
      position: "absolute",
      insetBlock: "xs",
      left: "xs",
      width: "tab",
      borderRadius: "full",
      transition: "lens",
      "[data-held] > &": { pose: "pressed" },
      // The finger moves it now.
      "&[data-dragged]": { transition: "none" }
    },
    // On the corner of the icon.
    dot: {
      position: "absolute",
      top: "s",
      right: "xxl",
      width: "dot",
      height: "dot",
      borderRadius: "full",
      background: "tint.red"
    },
    tab: {
      position: "relative",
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
      "&[data-current]": { color: "tint.blue" }
    }
  }
})
