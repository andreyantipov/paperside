import type { JSX } from "@solidjs/web"
import type { ParentComponent } from "solid-js"
import { Button } from "../../actions/Button/button.tsx"
import { BackIcon } from "../../layout/Icon/icon.tsx"
import { fullPageStyle } from "./full-page.style.ts"

const styles = fullPageStyle()

/** A page whose content takes the whole screen and does not scroll, like that of a book. */
export const FullPage: ParentComponent<{ title: string; back: string; action?: JSX.Element; note?: string }> = (
  props
) => (
  <main class={styles.root}>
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
