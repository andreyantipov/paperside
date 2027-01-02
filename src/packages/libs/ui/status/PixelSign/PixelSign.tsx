import { createSignal, For, onSettled } from "solid-js"
import { pixelSignStyle } from "./PixelSign.style.ts"

const styles = pixelSignStyle()

/** A reader, two arrows and a tick, as Picco would draw them. */
const SIGNS = {
  reader: [".###.", ".#.#.", ".#.#.", ".#.#.", ".###."],
  arrows: ["...#.", "#####", ".....", "#####", ".#..."],
  tick: ["....#", "...##", "#.##.", "###..", ".#..."]
}
const PIXELS = 12
const TURNS = ["reader", "arrows"] as const
/** How long each of them stays. */
const STAY = 1200

const placesIn = (rows: ReadonlyArray<string>) =>
  rows.flatMap((row, y) => [...row.matchAll(/#/g)].map(({ index }) => ({ x: index, y })))

export type PixelSignProps = {
  /** While it works, its pixels go from one picture to the next. Then they become a tick. */
  readonly state: "working" | "done"
}

export const PixelSign = (props: PixelSignProps) => {
  const [turn, setTurn] = createSignal(0)
  onSettled(() => {
    const clock = setInterval(() => setTurn((at) => (at + 1) % TURNS.length), STAY)
    return () => clearInterval(clock)
  })
  const places = () => placesIn(SIGNS[props.state === "done" ? "tick" : TURNS[turn()]!])
  // Where a picture has fewer of them, some lie on top of others.
  const placeOf = (pixel: number) => places()[pixel % places().length]!
  return (
    <div class={styles.root} aria-hidden="true">
      <div class={styles.grid}>
        <For each={Array.from({ length: PIXELS }, (_, pixel) => pixel)}>
          {(pixel) => (
            <div
              class={styles.pixel}
              // A fifth of the way is a pixel and the gap beside it.
              style={{
                translate: `${placeOf(pixel).x * 125}% ${placeOf(pixel).y * 125}%`,
                "transition-delay": `${pixel * 15}ms`
              }}
            />
          )}
        </For>
      </div>
    </div>
  )
}
