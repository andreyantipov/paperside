import { sva } from "@ui/styled-system/css"

export const pageStyle = sva({
  slots: ["root", "bar", "barTitle", "action", "title", "note", "content"],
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
      gridTemplateColumns: "page",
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
      gridArea: "1 / 2",
      textStyle: "title",
      fontFamily: "serif",
      overflow: "hidden",
      textOverflow: "ellipsis",
      whiteSpace: "nowrap",
      opacity: "0",
      transition: "fade"
    },
    action: { gridArea: "1 / 3", display: "flex", gap: "s" },
    title: {
      textStyle: "largeTitle",
      fontFamily: "serif",
      paddingInline: "l",
      paddingTop: "s",
      paddingBottom: "m",
      overflowWrap: "anywhere"
    },
    note: {
      textStyle: "subheadline",
      color: "label.secondary",
      minHeight: "icon",
      paddingInline: "l",
      marginTop: "-m",
      marginBottom: "l"
    },
    // It fills what the title and the tab bar leave, so a spinner or a notice is in the middle of it.
    content: { flex: "1", display: "flex", flexDirection: "column" }
  },
  variants: {
    scrolled: { true: { barTitle: { opacity: "1" } } },
    /** Nothing leads back from it, so its title stands in the bar beside the buttons. */
    first: {
      true: {
        title: {
          gridArea: "1 / 1 / 2 / 3",
          paddingInline: "0",
          paddingBlock: "0",
          whiteSpace: "nowrap",
          transformOrigin: "left",
          transition: "shrink"
        },
        // What follows starts below the fade.
        bar: { marginBottom: "m" }
      }
    }
  },
  compoundVariants: [{ scrolled: true, first: true, css: { title: { pose: "shrunk" } } }]
})
