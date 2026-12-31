import type { JSX } from "@solidjs/web"
import type { ParentComponent } from "solid-js"
import { Button } from "@ui/actions/Button/Button.tsx"
import { BackIcon } from "@ui/layout/Icon/Icon.tsx"
import type { Pull } from "./FullPage.primitive.ts"
import { fullPageStyle } from "./FullPage.style.ts"

export { createPull, type Pull } from "./FullPage.primitive.ts"

const styles = fullPageStyle()

/** Lies over the page that it was opened from, and does not scroll, like an open book. A pull down closes it. */
export const FullPage: ParentComponent<{
  title: string
  back: string
  pull: Pull
  action?: JSX.Element
  note?: string
}> = (props) => (
  <main class={styles.root} ref={(page) => props.pull.hold(page)}>
    <header class={styles.bar}>
      <Button kind="round" label="Back" href={props.back}>
        <BackIcon />
      </Button>
      <h1 class={styles.title}>{props.title}</h1>
      <span class={styles.action}>{props.action}</span>
    </header>
    <div class={styles.content}>{props.children}</div>
    <p class={styles.note}>{props.note}</p>
  </main>
)
