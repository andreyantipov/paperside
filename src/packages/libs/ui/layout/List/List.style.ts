import { sva } from "@ui/styled-system/css"

export const groupStyle = sva({
  slots: ["root", "title", "rows", "note"],
  base: {
    root: { marginInline: "l", marginBottom: "xxl" },
    title: { textStyle: "headline", color: "label.secondary", paddingBottom: "s" },
    rows: {
      borderRadius: "group",
      background: "background.card",
      overflow: "hidden",
      "[role=dialog] &": { background: "background.sheetCard" },
      // A line between two rows starts where the text does.
      "& > :not(:first-child) [data-body]": { borderTop: "line" }
    },
    note: { textStyle: "footnote", color: "label.secondary", paddingTop: "s" }
  }
})

export const rowStyle = sva({
  slots: ["root", "body", "title", "note", "more"],
  base: {
    root: {
      display: "flex",
      alignItems: "center",
      gap: "m",
      width: "full",
      paddingLeft: "l",
      textAlign: "start",
      // The group cuts off what is outside of the row.
      _focusVisible: { outlineOffset: "inside", borderRadius: "group" }
    },
    body: {
      display: "flex",
      alignItems: "center",
      flex: "1",
      gap: "m",
      minWidth: "0",
      minHeight: "row",
      paddingBlock: "s",
      marginRight: "l"
    },
    title: { flex: "auto", flexBasis: "2/5", minWidth: "0", overflowWrap: "anywhere" },
    note: { display: "block", textStyle: "footnote", color: "label.secondary" },
    more: { color: "label.tertiary", marginRight: "-xs", "& svg": { width: "iconM", strokeWidth: "bold" } }
  },
  variants: {
    press: {
      true: {
        root: {
          cursor: "pointer",
          "&:active": { background: "background.pressed" },
          _disabled: { opacity: "disabled" }
        }
      }
    },
    wide: { true: { body: { flexWrap: "wrap", rowGap: "0", paddingBottom: "0", paddingTop: "m" } } },
    color: { label: {}, blue: { root: { color: "tint.blue" } }, red: { root: { color: "tint.red" } } }
  }
})

export const detailStyle = sva({
  slots: ["root"],
  base: {
    root: {
      // It gives way before the title does.
      flexShrink: "999",
      minWidth: "0",
      color: "label.secondary",
      textAlign: "end",
      overflow: "hidden",
      textOverflow: "ellipsis",
      whiteSpace: "nowrap"
    }
  }
})

export const removableStyle = sva({
  slots: ["root", "row", "remove"],
  base: {
    root: {
      display: "flex",
      overflowX: "auto",
      scrollSnapType: "x",
      scrollSnapStrictness: "mandatory",
      overscrollBehaviorX: "contain",
      scrollbarWidth: "none"
    },
    row: { flex: "none", width: "full", scrollSnapAlign: "start" },
    remove: {
      flex: "none",
      paddingInline: "xl",
      color: "label.onTint",
      background: "tint.red",
      cursor: "pointer",
      scrollSnapAlign: "end"
    }
  }
})
