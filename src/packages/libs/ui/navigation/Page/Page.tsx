import type { JSX } from "@solidjs/web"
import { createSignal, onSettled, Show, type ParentComponent } from "solid-js"
import { Button } from "@ui/actions/Button/Button.tsx"
import { BackIcon } from "@ui/layout/Icon/Icon.tsx"
import { Answer } from "@ui/status/Answer/Answer.tsx"
import { pageStyle } from "./Page.style.ts"

/** A page with a large title, which becomes a small one in the bar as the page scrolls. */
export const Page: ParentComponent<{
  title: string
  /** One line under the title. A page that has one keeps its place while it is empty. */
  note?: string | undefined
  back?: string | undefined
  action?: JSX.Element
  /** Another page lies over it. */
  covered?: boolean
}> = (props) => {
  const [scrolled, setScrolled] = createSignal(false)
  const styles = () => pageStyle({ scrolled: scrolled(), first: !props.back })
  onSettled(() => {
    const look = () => setScrolled(scrollY > (props.back ? 40 : 8))
    addEventListener("scroll", look, { passive: true })
    return () => removeEventListener("scroll", look)
  })
  const Title = () => <h1 class={styles().title}>{props.title}</h1>
  return (
    <main class={styles().root} inert={props.covered ?? false}>
      <header class={styles().bar}>
        <Show when={props.back} fallback={<Title />}>
          {(back) => (
            <Button kind="round" label="Back" href={back()}>
              <BackIcon />
            </Button>
          )}
        </Show>
        <span class={styles().barTitle} aria-hidden="true">
          {props.title}
        </span>
        <span class={styles().action}>{props.action}</span>
      </header>
      <Show when={props.back}>
        <Title />
      </Show>
      <Show when={props.note !== undefined}>
        <p class={styles().note} aria-live="polite">
          {props.note}
        </p>
      </Show>
      <div class={styles().content}>
        <Answer on={props.title}>{props.children}</Answer>
      </div>
    </main>
  )
}
