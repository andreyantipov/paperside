/** Named as in the guidelines of Apple: by what they are for, and only a tint by how it looks. */
import { mode } from "@ui/theme/format.ts"

export const colors = {
  background: {
    page: mode("#f2f2f7", "#000000"),
    card: mode("#ffffff", "#1c1c1e"),
    sheet: mode("#f2f2f7", "#1c1c1e"),
    sheetCard: mode("#ffffff", "#2c2c2e"),
    pressed: mode("#e5e5ea", "#3a3a3c"),
    /** Over the page, under what is open. */
    dim: mode("rgb(0 0 0 / 20%)", "rgb(0 0 0 / 48%)")
  },
  label: {
    primary: mode("#000000", "#ffffff"),
    secondary: mode("rgb(60 60 67 / 60%)", "rgb(235 235 245 / 60%)"),
    tertiary: mode("rgb(60 60 67 / 30%)", "rgb(235 235 245 / 30%)"),
    onTint: mode("#ffffff", "#ffffff")
  },
  fill: {
    control: mode("rgb(118 118 128 / 12%)", "rgb(118 118 128 / 24%)"),
    track: mode("rgb(120 120 128 / 16%)", "rgb(120 120 128 / 32%)"),
    segment: mode("#ffffff", "#636366"),
    separator: mode("rgb(60 60 67 / 18%)", "rgb(255 255 255 / 15%)")
  },
  tint: {
    blue: mode("#0088ff", "#0091ff"),
    green: mode("#34c759", "#30d158"),
    orange: mode("#ff8d28", "#ff9230"),
    red: mode("#ff383c", "#ff4245"),
    indigo: mode("#6155f5", "#6d7cff"),
    gray: mode("#8e8e93", "#8e8e93")
  },
  /** What Picco draws looks the same in the dark. */
  picco: { paper: mode("#ececea", "#ececea"), ink: mode("#000000", "#000000") },
  glass: {
    regular: mode("rgb(255 255 255 / 60%)", "rgb(50 50 54 / 52%)"),
    /** Under words that have to be read, like those of an alert. */
    thick: mode("rgb(250 250 252 / 92%)", "rgb(40 40 42 / 92%)"),
    edge: mode("rgb(255 255 255 / 70%)", "rgb(255 255 255 / 10%)"),
    light: mode("rgb(255 255 255 / 100%)", "rgb(255 255 255 / 50%)"),
    /** What lies in the glass is darker than the glass. */
    lens: mode("rgb(0 0 0 / 8%)", "rgb(0 0 0 / 38%)")
  }
}
