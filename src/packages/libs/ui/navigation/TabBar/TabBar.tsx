import type { JSX } from "@solidjs/web"
import { createEffect, For, Show } from "solid-js"
import { createLens } from "./TabBar.primitive.ts"
import { tabBarStyle } from "./TabBar.style.ts"

const styles = tabBarStyle()

export type TabBarProps = {
  readonly tabs: ReadonlyArray<{ title: string; href: string; icon: () => JSX.Element; isNew?: boolean }>
  readonly isCurrent: (href: string) => boolean
  /** Another page lies over it. */
  readonly covered?: boolean
}

/** Its tabs are links to pages. */
export const TabBar = (props: TabBarProps) => {
  const current = () => props.tabs.findIndex((tab) => props.isCurrent(tab.href))
  const lens = createLens(current)
  createEffect(current, (index, before) => lens.move(index, before))
  return (
    <nav class={styles.root} ref={lens.bar} inert={props.covered ?? false} {...lens.handlers}>
      <span class={styles.lens} ref={lens.lens} />
      <For each={props.tabs}>
        {(tab) => (
          <a
            class={styles.tab}
            href={tab.href}
            draggable="false"
            data-current={props.isCurrent(tab.href) ? "" : undefined}
          >
            {tab.icon()}
            <Show when={tab.isNew}>
              <span class={styles.dot} role="img" aria-label="New" />
            </Show>
            {tab.title}
          </a>
        )}
      </For>
    </nav>
  )
}
