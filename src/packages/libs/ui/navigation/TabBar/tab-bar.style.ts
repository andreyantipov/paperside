import { sva } from "../../styled-system/css"

export const tabBarStyle = sva({
  slots: ["root", "tab"],
  base: {
    root: {
      layerStyle: "glass",
      position: "fixed",
      zIndex: "3",
      bottom: "max(env(safe-area-inset-bottom), 21px)",
      left: "50%",
      translate: "-50% 0",
      display: "flex",
      padding: "4px",
      borderRadius: "full",
      // It stays in place while the pages slide.
      viewTransitionName: "tabs"
    },
    tab: {
      display: "flex",
      flexDirection: "column",
      alignItems: "center",
      justifyContent: "center",
      gap: "1px",
      width: "104px",
      height: "54px",
      borderRadius: "full",
      textStyle: "tab",
      transition: "background 0.3s, color 0.2s",
      "& svg": { width: "27px", height: "27px" },
      "&[data-current]": { color: "blue", background: "fill" }
    }
  }
})
