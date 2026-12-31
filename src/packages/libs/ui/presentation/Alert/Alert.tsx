import { buttonStyle } from "@ui/actions/Button/Button.style.ts"
import { Problem } from "@ui/status/Problem/Problem.tsx"
import * as Primitive from "./Alert.primitive.ts"
import { alertStyle } from "./Alert.style.ts"

const styles = alertStyle()
const cancel = buttonStyle({ color: "label" })
const confirm = buttonStyle({ color: "red" })

/** Opens an alert. The thing that the alert is about goes with it: `open({ payload })`. */
export type AlertController<Item = undefined> = Primitive.Controller<Item>
export const createAlert = <Item = undefined,>(): AlertController<Item> => Primitive.createController<Item>()

/** The question before something is deleted for good. It closes when `onConfirm` succeeds. */
export const DeleteAlert = <Item,>(props: {
  controller: AlertController<Item>
  title: (item: Item) => string
  text: (item: Item) => string
  onConfirm: (item: Item) => Promise<unknown>
}) => (
  <Primitive.Root controller={props.controller}>
    <Primitive.Backdrop class={styles.backdrop} />
    <Primitive.Content<Item> class={styles.content}>
      {(state) => (
        <>
          <Primitive.Title class={styles.title}>{props.title(state.payload as Item)}</Primitive.Title>
          <Primitive.Description class={styles.text}>{props.text(state.payload as Item)}</Primitive.Description>
          <Primitive.Close
            action={() => props.onConfirm(state.payload as Item)}
            render={(part, { error }) => (
              <>
                <Problem error={error} />
                <div class={styles.actions}>
                  <Primitive.Close class={cancel.root}>Cancel</Primitive.Close>
                  <button {...part} class={confirm.root}>
                    Delete
                  </button>
                </div>
              </>
            )}
          />
        </>
      )}
    </Primitive.Content>
  </Primitive.Root>
)
