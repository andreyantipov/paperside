import type { JSX } from "@solidjs/web"
import type { ParentComponent } from "solid-js"
import { noticeStyle } from "./Notice.style.ts"

const styles = noticeStyle()

/** What a page says when it has nothing else to show. */
export const Notice: ParentComponent<{ icon?: JSX.Element; title: string; text: string }> = (props) => (
  <div class={styles.root}>
    {props.icon}
    <p class={styles.title}>{props.title}</p>
    <p class={styles.text}>{props.text}</p>
    {props.children}
  </div>
)
