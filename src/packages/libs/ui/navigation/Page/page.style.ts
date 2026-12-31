import { sva } from "../../styled-system/css"

export const pageStyle = sva({
  slots: ["root", "bar", "barTitle", "action", "title"],
  base: {
    root: {
      maxWidth: "44rem",
      marginInline: "auto",
      paddingBottom: "calc(110px + env(safe-area-inset-bottom))"
    },
    bar: {
      position: "sticky",
      zIndex: "2",
      top: "0",
      display: "grid",
      gridTemplateColumns: "44px minmax(0, 1fr) 44px",
      alignItems: "center",
      gap: "12px",
      minHeight: "calc(env(safe-area-inset-top) + 50px)",
      paddingTop: "calc(env(safe-area-inset-top) + 6px)",
      paddingInline: "16px",
      // Safari takes the colour behind the clock from here. With a gradient it would keep the
      // old one when the iPhone turns dark.
      backgroundColor: "page",
      // The page fades out below the bar instead of ending at a line.
      _after: {
        content: '""',
        position: "absolute",
        zIndex: "-1",
        inset: "100% 0 auto",
        height: "10px",
        background: "linear-gradient(token(colors.page), transparent)",
        pointerEvents: "none"
      }
    },
    barTitle: {
      gridColumn: "2",
      textStyle: "headline",
      textAlign: "center",
      overflow: "hidden",
      textOverflow: "ellipsis",
      whiteSpace: "nowrap",
      opacity: "0",
      transition: "opacity 0.2s"
    },
    action: { gridColumn: "3" },
    title: { textStyle: "largeTitle", padding: "10px 20px 12px", overflowWrap: "anywhere" }
  },
  variants: { scrolled: { true: { barTitle: { opacity: "1" } } } }
})
