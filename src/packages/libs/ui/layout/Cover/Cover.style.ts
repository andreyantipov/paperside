import { sva } from "@ui/styled-system/css"

export const coversStyle = sva({
  slots: ["root"],
  base: {
    root: {
      display: "grid",
      gridTemplateColumns: "covers",
      columnGap: "xl",
      rowGap: "l",
      marginInline: "l",
      marginBottom: "xxl"
    }
  }
})

export const jacketStyle = sva({
  slots: ["root", "printed", "picture", "drawn", "name", "writer"],
  base: {
    // The books stand on the same line, whatever their height.
    root: { position: "relative", display: "block", flex: "none", aspectRatio: "cover" },
    printed: {
      position: "absolute",
      insetInline: "0",
      bottom: "0",
      maxHeight: "full",
      overflow: "hidden",
      borderRadius: "cover",
      boxShadow: "cover",
      _after: { content: '""', position: "absolute", inset: "0", layerStyle: "spine", borderRadius: "cover" }
    },
    picture: { display: "block", width: "full", height: "auto" },
    drawn: {
      position: "absolute",
      inset: "0",
      display: "flex",
      flexDirection: "column",
      justifyContent: "space-between",
      paddingBlock: "xl",
      paddingInline: "l",
      overflow: "hidden",
      borderRadius: "cover",
      boxShadow: "cover",
      color: "label.onTint",
      textAlign: "center",
      _after: { content: '""', position: "absolute", inset: "0", layerStyle: "spine", borderRadius: "cover" }
    },
    name: { textStyle: "headline", lineClamp: "4", overflowWrap: "anywhere" },
    writer: { textStyle: "footnote", opacity: "faded", lineClamp: "2", overflowWrap: "anywhere" }
  },
  variants: {
    opens: {
      true: { printed: { viewTransitionName: "book" }, drawn: { viewTransitionName: "book" } }
    },
    small: { true: { root: { width: "touch", marginBlock: "s" } }, false: { root: { width: "full" } } },
    tone: {
      blue: { drawn: { layerStyle: "jacket.blue" } },
      gray: { drawn: { layerStyle: "jacket.gray" } },
      green: { drawn: { layerStyle: "jacket.green" } },
      brown: { drawn: { layerStyle: "jacket.brown" } },
      plum: { drawn: { layerStyle: "jacket.plum" } }
    }
  }
})

export const coverStyle = sva({
  slots: ["root", "press", "foot", "note", "remote", "more"],
  base: {
    root: { display: "flex", flexDirection: "column", minWidth: "0" },
    press: {
      display: "block",
      width: "full",
      borderRadius: "cover",
      cursor: "pointer",
      transition: "press",
      "&:active": { pose: "sunk" }
    },
    foot: {
      display: "flex",
      alignItems: "center",
      gap: "s",
      height: "touch",
      color: "label.secondary",
      "& svg": { width: "iconM", height: "iconM" }
    },
    note: { flex: "1", textStyle: "footnote", fontVariantNumeric: "tabular-nums" },
    remote: { display: "grid", placeItems: "center" },
    more: {
      display: "grid",
      placeItems: "center",
      width: "touch",
      height: "touch",
      marginRight: "-m",
      borderRadius: "full",
      cursor: "pointer",
      "& svg": { strokeWidth: "bold" },
      "&:active": { opacity: "pressed" }
    }
  }
})
