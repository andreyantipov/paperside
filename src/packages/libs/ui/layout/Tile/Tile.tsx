import type { ParentComponent } from "solid-js"
import { tileStyle } from "./Tile.style.ts"

/** An icon on a coloured square, as in the settings of the iPhone. */
export const Tile: ParentComponent<{ color: "blue" | "green" | "orange" | "indigo" | "gray" | "paper" }> = (props) => (
  <span class={tileStyle({ color: props.color }).root}>{props.children}</span>
)
