import type { JSX } from "@solidjs/web"
import type { ParentComponent } from "solid-js"
import { Button } from "../../actions/Button/button.tsx"
import { CloseIcon } from "../../layout/Icon/icon.tsx"
import * as Primitive from "./sheet.primitive.ts"
import { sheetStyle } from "./sheet.style.ts"

const styles = sheetStyle()

/** It slides up from the bottom and can be pulled down again. */
export const Sheet: ParentComponent<{
  title: string
  open: boolean
  onClose: () => void
  action?: JSX.Element
}> = (props) => (
  <Primitive.Root open={props.open} onOpenChange={(open) => open || props.onClose()}>
    <Primitive.Backdrop class={styles.backdrop} />
    <Primitive.Content class={styles.content} initialFocus="content">
      <div class={styles.grip} aria-hidden="true" />
      <div class={styles.bar}>
        <Button kind="round" label="Close" onPress={() => props.onClose()}>
          <CloseIcon />
        </Button>
        <Primitive.Title class={styles.title}>{props.title}</Primitive.Title>
        {props.action}
      </div>
      {props.children}
    </Primitive.Content>
  </Primitive.Root>
)
