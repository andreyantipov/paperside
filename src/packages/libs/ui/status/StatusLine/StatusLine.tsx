import { Show } from "solid-js"
import { statusLineStyle } from "./StatusLine.style.ts"

export type StatusLineProps = {
  readonly text: string
  /** The light before the text is green. */
  readonly on: boolean
  /** What can be done about it. Then the whole line is a button. */
  readonly action?: { readonly title: string; readonly onPress: () => void } | undefined
}

/** Whether something works, at a glance. */
export const StatusLine = (props: StatusLineProps) => {
  const styles = () => statusLineStyle({ on: props.on })
  const Content = () => (
    <>
      <span class={styles().dot} aria-hidden="true" />
      <span aria-live="polite">{props.text}</span>
    </>
  )
  return (
    <Show
      when={props.action}
      fallback={
        <div class={styles().root}>
          <Content />
        </div>
      }
    >
      {(action) => (
        <button type="button" class={styles().root} onClick={() => action().onPress()}>
          <Content />
          <span class={styles().action}>{action().title}</span>
        </button>
      )}
    </Show>
  )
}
