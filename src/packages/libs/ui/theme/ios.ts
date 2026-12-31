/** The look of the current iOS: its colours, type and shapes, light and dark after the system. */
import { defineGlobalStyles } from "@pandacss/dev"

const mode = (light: string, dark: string) => ({ value: { base: light, _osDark: dark } })
/** Sizes grow with the text size chosen on the iPhone, where the body text is 17 points. */
const pt = (points: number) => `${points / 17}rem`
const text = (size: number, line: number, weight: number, spacing = 0) => ({
  value: { fontSize: pt(size), lineHeight: pt(line), fontWeight: `${weight}`, letterSpacing: `${spacing}px` }
})

export const theme = {
  tokens: {
    fonts: { system: { value: "-apple-system, system-ui, sans-serif" } },
    radii: {
      group: { value: "26px" },
      menu: { value: "28px" },
      sheet: { value: "36px" },
      tile: { value: "7px" },
      full: { value: "999px" }
    },
    easings: { system: { value: "cubic-bezier(0.32, 0.72, 0, 1)" } }
  },
  semanticTokens: {
    colors: {
      page: mode("#f2f2f7", "#000000"),
      card: mode("#ffffff", "#1c1c1e"),
      sheet: mode("#f2f2f7", "#1c1c1e"),
      sheetCard: mode("#ffffff", "#2c2c2e"),
      pressed: mode("#e5e5ea", "#3a3a3c"),
      label: mode("#000000", "#ffffff"),
      secondary: mode("rgb(60 60 67 / 60%)", "rgb(235 235 245 / 60%)"),
      tertiary: mode("rgb(60 60 67 / 30%)", "rgb(235 235 245 / 30%)"),
      separator: mode("rgb(60 60 67 / 18%)", "rgb(255 255 255 / 15%)"),
      fill: mode("rgb(118 118 128 / 12%)", "rgb(118 118 128 / 24%)"),
      segment: mode("#ffffff", "#636366"),
      track: mode("rgb(120 120 128 / 16%)", "rgb(120 120 128 / 32%)"),
      blue: mode("#0088ff", "#0091ff"),
      green: mode("#34c759", "#30d158"),
      orange: mode("#ff8d28", "#ff9230"),
      red: mode("#ff383c", "#ff4245"),
      indigo: mode("#6155f5", "#6d7cff"),
      gray: mode("#8e8e93", "#8e8e93"),
      glass: mode("rgb(255 255 255 / 68%)", "rgb(44 44 46 / 62%)"),
      // Under words that have to be read, like those of an alert.
      thickGlass: mode("rgb(250 250 252 / 92%)", "rgb(40 40 42 / 92%)"),
      glassEdge: mode("rgb(255 255 255 / 90%)", "rgb(255 255 255 / 16%)"),
      dim: mode("rgb(0 0 0 / 20%)", "rgb(0 0 0 / 48%)")
    },
    shadows: {
      glass: mode("0 8px 32px rgb(0 0 0 / 12%), 0 0 1px rgb(0 0 0 / 20%)", "0 8px 32px rgb(0 0 0 / 40%)")
    }
  },
  layerStyles: {
    // The material of everything that floats above a page.
    glass: {
      value: {
        background: "glass",
        backdropFilter: "blur(24px) saturate(180%)",
        boxShadow: "inset 0 0 0 0.5px token(colors.glassEdge), token(shadows.glass)"
      }
    },
    thickGlass: {
      value: {
        background: "thickGlass",
        backdropFilter: "blur(24px) saturate(180%)",
        boxShadow: "inset 0 0 0 0.5px token(colors.glassEdge), token(shadows.glass)"
      }
    }
  },
  textStyles: {
    largeTitle: text(34, 41, 700, 0.4),
    title: text(22, 28, 700, -0.26),
    headline: text(17, 22, 600, -0.43),
    body: text(17, 22, 400, -0.43),
    subheadline: text(15, 20, 400, -0.23),
    footnote: text(13, 18, 400, -0.08),
    tab: { value: { fontSize: "10px", lineHeight: "12px", fontWeight: "600" } }
  },
  keyframes: {
    appear: { from: { opacity: "0" } },
    turn: { to: { rotate: "360deg" } },
    fromRight: { from: { transform: "translateX(100%)" } },
    fromLeft: { from: { transform: "translateX(-30%)" } },
    toRight: { to: { transform: "translateX(100%)" } },
    toLeft: { to: { transform: "translateX(-30%)" } }
  }
}

const slide = (name: string) => `${name} 0.42s token(easings.system) both`

export const globalCss = defineGlobalStyles({
  html: {
    fontFamily: "system",
    fontSize: "17px",
    color: "label",
    background: "page",
    colorScheme: "light dark",
    WebkitTextSizeAdjust: "100%",
    WebkitTapHighlightColor: "transparent",
    WebkitFontSmoothing: "antialiased",
    // The size of the text that is chosen in the settings of the iPhone.
    "@supports (-webkit-touch-callout: none)": { font: "-apple-system-body" }
  },
  body: { textStyle: "body", minHeight: "100dvh", overflowX: "clip" },
  "a, button, label, [role=menuitem]": { WebkitTouchCallout: "none", userSelect: "none", touchAction: "manipulation" },
  ":focus-visible": { outline: "3px solid token(colors.blue)", outlineOffset: "2px" },

  // A page comes in from the right and goes back to the right, over the one below it.
  "::view-transition-group(root)": { animationDuration: "0s" },
  "::view-transition-old(root), ::view-transition-new(root)": { mixBlendMode: "normal" },
  "::view-transition-old(tabs)": { display: "none" },
  "::view-transition-new(tabs)": { animation: "none" },
  "html[data-turn=forward]::view-transition-new(root)": { animation: slide("fromRight") },
  "html[data-turn=forward]::view-transition-old(root)": { animation: slide("toLeft") },
  "html[data-turn=back]::view-transition-new(root)": { animation: slide("fromLeft") },
  "html[data-turn=back]::view-transition-old(root)": { animation: slide("toRight"), zIndex: "1" }
})
