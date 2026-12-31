import type { JSX } from "@solidjs/web"
import { For } from "solid-js"
import { tabBarStyle } from "./tab-bar.style.ts"

const styles = tabBarStyle()

/** Its tabs are links to pages, so they need no primitive. */
export const TabBar = (props: {
  tabs: ReadonlyArray<{ title: string; href: string; icon: () => JSX.Element }>
  isCurrent: (href: string) => boolean
}) => (
  <nav class={styles.root}>
    <For each={props.tabs}>
      {(tab) => (
        <a class={styles.tab} href={tab.href} data-current={props.isCurrent(tab.href) ? "" : undefined}>
          {tab.icon()}
          {tab.title}
        </a>
      )}
    </For>
  </nav>
)
