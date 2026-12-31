import type { ParentComponent } from "solid-js"
import { MoreIcon } from "../Icon/icon.tsx"
import * as Primitive from "./disclosure.primitive.ts"
import { disclosureStyle } from "./disclosure.style.ts"

const styles = disclosureStyle()

/** A row of a group that opens to show the rows inside it. */
export const Disclosure: ParentComponent<{ title: string }> = (props) => (
  <Primitive.Root>
    <Primitive.Trigger class={styles.trigger}>
      <span data-body class={styles.title}>
        {props.title}
        <span data-arrow class={styles.arrow}>
          <MoreIcon />
        </span>
      </span>
    </Primitive.Trigger>
    <Primitive.Panel class={styles.panel}>{props.children}</Primitive.Panel>
  </Primitive.Root>
)
