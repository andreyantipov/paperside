import { sva } from "@ui/styled-system/css"

// Not `_active`: the router marks links to the pages above the open one with `data-active`.
export const buttonStyle = sva({
  slots: ["root"],
  base: {
    root: {
      position: "relative",
      display: "inline-grid",
      placeItems: "center",
      flex: "none",
      borderRadius: "full",
      cursor: "pointer",
      _disabled: { opacity: "disabled" }
    }
  },
  variants: {
    kind: {
      /** A round one of glass, for the bar of a page or a sheet. */
      round: {
        root: {
          layerStyle: "glass",
          width: "touch",
          height: "touch",
          color: "label.primary",
          transition: "press",
          "&:active": { pose: "pressed" }
        }
      },
      confirm: {
        root: {
          width: "touch",
          height: "touch",
          color: "label.onTint",
          background: "tint.blue",
          boxShadow: "glass",
          transition: "press",
          "&:active": { pose: "pressed" }
        }
      },
      large: {
        root: {
          minHeight: "row",
          paddingInline: "xl",
          textStyle: "headline",
          color: "tint.blue",
          background: "fill.control",
          "&:active": { opacity: "pressed" }
        }
      },
      /** What a sheet is for. It takes the whole width. */
      prominent: {
        root: {
          minHeight: "row",
          paddingInline: "xl",
          textStyle: "headline",
          color: "label.onTint",
          background: "tint.blue",
          "&:active": { opacity: "pressed" }
        }
      },
      /** Only words, below a prominent one. */
      plain: {
        root: {
          minHeight: "touch",
          paddingInline: "xl",
          textStyle: "body",
          color: "tint.blue",
          "&:active": { opacity: "pressed" }
        }
      },
      small: {
        root: {
          minHeight: "field",
          paddingInline: "l",
          textStyle: "subheadline",
          color: "tint.blue",
          background: "fill.control",
          "&:active": { opacity: "pressed" }
        }
      }
    },
    busy: { true: { root: { "& svg": { animation: "turn" } } } },
    on: {
      true: {
        root: {
          _after: {
            content: '""',
            position: "absolute",
            top: "xxs",
            right: "xxs",
            width: "dot",
            height: "dot",
            borderRadius: "full",
            background: "tint.green"
          }
        }
      }
    },
    color: { label: { root: { color: "label.primary" } }, red: { root: { color: "tint.red" } } }
  },
  defaultVariants: { kind: "large" }
})
