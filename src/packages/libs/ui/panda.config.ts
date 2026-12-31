import { defineConfig } from "@pandacss/dev"
import { globalCss, theme, utilities } from "./theme/ios/index.ts"

export default defineConfig({
  // Only the preset with the conditions and the properties: every colour and size is ours.
  presets: ["@pandacss/preset-base"],
  preflight: true,
  // A size, a gap or a colour that is not in the theme is a type error. The linter forbids `[…]`, which lets one through.
  strictTokens: true,
  include: ["./*/*/*.style.ts"],
  outdir: "styled-system",
  theme,
  utilities: { extend: utilities },
  globalCss
})
