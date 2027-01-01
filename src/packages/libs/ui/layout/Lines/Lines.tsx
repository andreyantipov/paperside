/** A text to read, line by line. Some lines are things to do. */
import { For, Show } from "solid-js"
import { CheckedIcon, TodoIcon } from "@ui/layout/Icon/Icon.tsx"
import { linesStyle } from "./Lines.style.ts"

type Line = {
  readonly text: string
  /** Whether it is done, if it is something to do. */
  readonly done?: boolean | undefined
}

const root = linesStyle().root

export const Lines = (props: { lines: ReadonlyArray<Line> }) => (
  <div class={root}>
    <For each={props.lines}>
      {(line) => {
        const styles = linesStyle({ done: line.done ?? false })
        return (
          <p class={styles.line}>
            <Show when={line.done !== undefined}>
              <span role="img" aria-label={line.done ? "Done" : "To do"}>
                {line.done ? <CheckedIcon /> : <TodoIcon />}
              </span>
            </Show>
            <span class={styles.text}>{line.text}</span>
          </p>
        )
      }}
    </For>
  </div>
)
