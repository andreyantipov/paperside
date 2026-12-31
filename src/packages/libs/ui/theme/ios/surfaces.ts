/** What makes a surface: its edge, its shadow and its glass. */
import { mode } from "@ui/theme/format.ts"

export const opacity = {
  0: { value: "0" },
  1: { value: "1" },
  disabled: { value: "0.4" },
  pressed: { value: "0.6" },
  faded: { value: "0.7" }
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
  cover: { value: "0 2px 8px rgb(0 0 0 / 16%)" },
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
    backdropFilter: "blur(16px) saturate(200%)",
    // Light from above, which also shows on the lower edge.
    boxShadow:
      "inset 0 1px 0.5px -0.5px token(colors.glass.light), inset 0 -1px 0.5px -0.5px token(colors.glass.light), inset 0 0 0 0.5px token(colors.glass.edge), token(shadows.glass)"
  }
})

/** A drawn cover: cloth that gets darker to the bottom, with a thin frame. */
const jacket = (top: string, bottom: string) => ({
  value: {
    backgroundImage: `linear-gradient(${top}, ${bottom})`,
    _before: { content: '""', position: "absolute", inset: "s", border: "0.5px solid rgb(255 255 255 / 50%)" }
  }
})

export const layerStyles = {
  jacket: {
    blue: jacket("#2356b8", "#081d4d"),
    gray: jacket("#77777b", "#2c2c2e"),
    green: jacket("#2f7d5b", "#0c3324"),
    brown: jacket("#94603a", "#3c2212"),
    plum: jacket("#7d4a8f", "#301640")
  },
  /** The fold beside the back of a book, and the light on the edge of its cover. */
  spine: {
    value: {
      background:
        "linear-gradient(90deg, rgb(0 0 0 / 22%), rgb(255 255 255 / 28%) 2%, rgb(0 0 0 / 16%) 4.500%, transparent 7%)",
      boxShadow: "inset 0 0 0 0.5px rgb(255 255 255 / 14%)"
    }
  },
  glass: glass("glass.regular"),
  lens: {
    value: {
      background: "glass.lens",
      boxShadow: "inset 0 0.5px 0 token(colors.glass.edge), inset 0 -0.5px 0 token(colors.glass.edge)"
    }
  },
  /** Light in the colours of a thin film, which runs over a book as it opens. */
  sheen: {
    value: {
      background:
        "linear-gradient(110deg, transparent 32%, rgb(120 200 255 / 22%) 42%, rgb(255 255 255 / 55%) 50%, rgb(255 170 230 / 22%) 58%, transparent 68%) 0 0 / 250% 100% no-repeat",
      mixBlendMode: "screen"
    }
  },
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
