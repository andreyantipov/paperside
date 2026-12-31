import type { JSX } from "@solidjs/web"
import { createSignal, Errored, Loading, onSettled, Show, type ParentComponent } from "solid-js"
import { Button } from "@ui/actions/Button/Button.tsx"
import { BackIcon } from "@ui/layout/Icon/Icon.tsx"
import { Notice } from "@ui/layout/Notice/Notice.tsx"
import { Spinner } from "@ui/status/Spinner/Spinner.tsx"
import { messageOf } from "@ui/status/Problem/Problem.tsx"
import { pageStyle } from "./Page.style.ts"

/** A page with a large title, which moves into the bar as the page scrolls. */
export const Page: ParentComponent<{ title: string; back?: string | undefined; action?: JSX.Element }> = (props) => {
  let title!: HTMLHeadingElement
  const [scrolled, setScrolled] = createSignal(false)
  const styles = () => pageStyle({ scrolled: scrolled() })
  onSettled(() => {
    const watch = new IntersectionObserver(([entry]) => setScrolled(!entry!.isIntersecting), {
      rootMargin: "-70px 0px 0px"
    })
    watch.observe(title)
    return () => watch.disconnect()
  })
  return (
    <main class={styles().root}>
      <header class={styles().bar}>
        <Show when={props.back}>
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
      <h1 ref={title} class={styles().title}>
        {props.title}
      </h1>
      <div class={styles().content}>
        <Errored
          fallback={(error, reset) => (
            <Notice title="Picco is out of reach" text={messageOf(error())}>
              <Button onPress={reset}>Try Again</Button>
            </Notice>
          )}
        >
          <Loading fallback={<Spinner />} on={props.title}>
            {props.children}
          </Loading>
        </Errored>
      </div>
    </main>
  )
}
