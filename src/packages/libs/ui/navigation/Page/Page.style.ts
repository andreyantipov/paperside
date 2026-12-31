import { sva } from "@ui/styled-system/css"

export const pageStyle = sva({
  slots: ["root", "bar", "barTitle", "action", "title", "content"],
  base: {
    root: {
      display: "flex",
      flexDirection: "column",
      flex: "1",
      width: "full",
      maxWidth: "page",
      marginInline: "auto",
      paddingBottom: "tabBar"
    },
    bar: {
      position: "sticky",
      zIndex: "2",
      top: "0",
      display: "grid",
      gridTemplateColumns: "bar",
      alignItems: "center",
      gap: "m",
      minHeight: "bar",
      paddingTop: "clock",
      paddingInline: "l",
      // Safari takes the colour behind the clock from here. With a gradient it would keep the
      // old one when the iPhone turns dark.
      backgroundColor: "background.page",
      // The page fades out below the bar instead of ending at a line.
      _after: {
        content: '""',
        position: "absolute",
        zIndex: "-1",
        top: "full",
        insetInline: "0",
        height: "fade",
        layerStyle: "fade",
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
      transition: "fade"
    },
    action: { gridColumn: "3" },
    title: {
      textStyle: "largeTitle",
      paddingInline: "l",
      paddingTop: "s",
      paddingBottom: "m",
      overflowWrap: "anywhere"
    },
    // It fills what the title and the tab bar leave, so a spinner or a notice is in the middle of it.
    content: { flex: "1", display: "flex", flexDirection: "column" }
  },
  variants: { scrolled: { true: { barTitle: { opacity: "1" } } } }
})
