import { Show } from "solid-js"
import { problemStyle } from "./Problem.style.ts"

const styles = problemStyle()

export const messageOf = (error: unknown) => (error instanceof Error ? error.message : String(error ?? ""))

/** Why something failed. Without an error it is not there. */
export const Problem = (props: { error: unknown }) => (
  <Show when={messageOf(props.error)}>
    {(message) => (
      <p role="alert" class={styles.root}>
        {message()}
      </p>
    )}
  </Show>
)
