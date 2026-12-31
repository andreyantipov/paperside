import { Button } from "../../actions/Button/button.tsx"
import { Problem } from "../../layout/List/list.tsx"
import { createWork } from "../../work.ts"
import * as Primitive from "./alert.primitive.ts"
import { alertStyle } from "./alert.style.ts"

const styles = alertStyle()

/** The question before something is deleted for good. It closes when `onConfirm` succeeds. */
export function DeleteAlert(props: {
  title: string
  text: string
  open: boolean
  onClose: () => void
  onConfirm: () => Promise<unknown>
}) {
  const work = createWork()
  const confirm = async () => {
    if (await work.start(() => props.onConfirm())) props.onClose()
  }
  return (
    <Primitive.Root open={props.open} onOpenChange={(open) => open || props.onClose()}>
      <Primitive.Backdrop class={styles.backdrop} />
      <Primitive.Content class={styles.content}>
        <Primitive.Title class={styles.title}>{props.title}</Primitive.Title>
        <Primitive.Description class={styles.text}>{props.text}</Primitive.Description>
        <Problem text={work.error()} />
        <div class={styles.actions}>
          <Button color="label" onPress={() => props.onClose()}>
            Cancel
          </Button>
          <Button color="red" onPress={confirm}>
            Delete
          </Button>
        </div>
      </Primitive.Content>
    </Primitive.Root>
  )
}
