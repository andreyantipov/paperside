/** Letters, and the symbols that stand beside them. */
import tokens from "@paperside/tokens"
import { named, textIn } from "@ui/theme/format.ts"

/** The body text of an iPhone is 17 points. */
const text = textIn(17)

export const fonts = {
  system: { value: "-apple-system, system-ui, sans-serif" },
  serif: { value: "ui-serif, serif" }
}
export const fontWeights = { semibold: { value: "600" } }

export const textStyles = {
  largeTitle: text(tokens.text.largeTitle),
  title: text(tokens.text.title),
  headline: text(tokens.text.headline),
  body: text(tokens.text.body),
  subheadline: text(tokens.text.subheadline),
  footnote: text(tokens.text.footnote),
  tab: { value: { fontSize: "10px", lineHeight: "12px", fontWeight: "600" } },
  stepper: { value: { fontSize: "22px", lineHeight: "1" } }
}

/** The weights of the symbols of iOS. */
export const strokeWidth = named("strokeWidth", {
  thin: "1.2",
  regular: "1.8",
  medium: "2.2",
  semibold: "2.4",
  bold: "2.6"
})
