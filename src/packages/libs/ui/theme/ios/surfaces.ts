/** What makes a surface: its edge, its shadow and its glass. */
import { mode } from "@ui/theme/format.ts"

export const opacity = {
  0: { value: "0" },
  1: { value: "1" },
  disabled: { value: "0.4" },
  pressed: { value: "0.6" }
}

export const borders = {
  // Only an outline is taken away. In high contrast the system still draws a transparent one.
  none: { value: "2px solid transparent" },
  line: { value: "0.5px solid {colors.fill.separator}" },
  ring: { value: "3px solid {colors.fill.control}" }
}

export const shadows = {
  segment: { value: "0 1px 4px rgb(0 0 0 / 12%)" },
  switch: { value: "0 1px 4px rgb(0 0 0 / 15%)" },
  slider: { value: "0 1px 6px rgb(0 0 0 / 22%)" }
}

/** Unlike the others, this one depends on the mode. */
export const floatingShadows = {
  glass: mode("0 8px 32px rgb(0 0 0 / 12%), 0 0 1px rgb(0 0 0 / 20%)", "0 8px 32px rgb(0 0 0 / 40%)")
}

/** The material of everything that floats above a page. */
const glass = (background: string) => ({
  value: {
    background,
    backdropFilter: "blur(24px) saturate(180%)",
    boxShadow: "inset 0 0 0 0.5px token(colors.glass.edge), token(shadows.glass)"
  }
})

export const layerStyles = {
  glass: glass("glass.regular"),
  thickGlass: glass("glass.thick"),
  /** Some of the page stays visible above a sheet. ui-sdk gives the height without the keyboard, and only inside a sheet. */
  sheet: {
    value: {
      maxHeight: "calc(var(--visual-viewport-height) - env(safe-area-inset-top) - token(spacing.xl))",
      background: "background.sheet",
      boxShadow: "glass"
    }
  },
  fade: { value: { background: "linear-gradient(token(colors.background.page), transparent)" } }
}
