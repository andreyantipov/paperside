/** The few pieces that every page is made of. */
import { createSignal, Errored, Loading, Show, type ParentComponent } from "solid-js"
import type { JSX } from "@solidjs/web"
import { link } from "../route.ts"

export const messageOf = (error: unknown) => (error instanceof Error ? error.message : String(error))

export const Page: ParentComponent<{ title: string; back?: string | undefined; action?: JSX.Element }> = (props) => (
  <main>
    <header>
      <Show when={props.back}>
        {(back) => (
          <a class="back" href={link(back())}>
            Back
          </a>
        )}
      </Show>
      <h1>{props.title}</h1>
      {props.action}
    </header>
    <Errored
      fallback={(error, reset) => (
        <div class="notice" role="alert">
          <p>{messageOf(error())}</p>
          <button onClick={reset}>Try again</button>
        </div>
      )}
    >
      <Loading fallback={<p class="notice">Loading…</p>}>{props.children}</Loading>
    </Errored>
  </main>
)

export const Group: ParentComponent<{ title?: string; note?: string }> = (props) => (
  <section>
    <Show when={props.title}>
      <h2>{props.title}</h2>
    </Show>
    <div class="group">{props.children}</div>
    <Show when={props.note}>
      <p class="note">{props.note}</p>
    </Show>
  </section>
)

/** Runs `work` on a press, one at a time, and shows why it failed. */
export function createWork() {
  const [busy, setBusy] = createSignal(false)
  const [error, setError] = createSignal("")
  const start = async (work: () => Promise<unknown>) => {
    setBusy(true)
    setError("")
    try {
      await work()
      return true
    } catch (cause) {
      setError(messageOf(cause))
      return false
    } finally {
      setBusy(false)
    }
  }
  return { busy, error, start }
}

export const Problem = (props: { text: string }) => (
  <Show when={props.text}>
    <p class="problem" role="alert">
      {props.text}
    </p>
  </Show>
)

/** A sheet that slides up from the bottom. Mount it to open it. */
export const Sheet: ParentComponent<{ title: string; onClose: () => void }> = (props) => (
  <dialog
    ref={(element) => queueMicrotask(() => element.showModal())}
    aria-label={props.title}
    onClose={() => props.onClose()}
    onClick={(event) => event.target === event.currentTarget && event.currentTarget.close()}
  >
    <div class="sheet">
      <h2>{props.title}</h2>
      {props.children}
      <form method="dialog">
        <button class="wide">Cancel</button>
      </form>
    </div>
  </dialog>
)
