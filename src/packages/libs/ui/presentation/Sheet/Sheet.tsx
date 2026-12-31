import type { JSX } from "@solidjs/web"
import { buttonStyle } from "@ui/actions/Button/Button.style.ts"
import { CloseIcon } from "@ui/layout/Icon/Icon.tsx"
import * as Primitive from "./Sheet.primitive.ts"
import { sheetStyle } from "./Sheet.style.ts"

const styles = sheetStyle()
const close = buttonStyle({ kind: "round" })

/** Opens a sheet and closes it. The thing that the sheet is about goes with it: `open({ payload })`. */
export type SheetController<Item = undefined> = Primitive.Controller<Item>
export const createSheet = <Item = undefined,>(): SheetController<Item> => Primitive.createController<Item>()

/** It slides up from the bottom and can be pulled down again. */
export const Sheet = <Item,>(props: {
  controller: SheetController<Item>
  title: (item: Item) => string
  /** At the right end of the bar. */
  action?: (item: Item) => JSX.Element
  children: (item: Item) => JSX.Element
}) => (
  <Primitive.Root controller={props.controller}>
    <Primitive.Backdrop class={styles.backdrop} />
    <Primitive.Content<Item> class={styles.content} initialFocus="content">
      {(state) => (
        <>
          <div class={styles.grip} aria-hidden="true" />
          <div class={styles.bar}>
            <Primitive.Close class={close.root} aria-label="Close">
              <CloseIcon />
            </Primitive.Close>
            <Primitive.Title class={styles.title}>{props.title(state.payload as Item)}</Primitive.Title>
            {props.action?.(state.payload as Item)}
          </div>
          {props.children(state.payload as Item)}
        </>
      )}
    </Primitive.Content>
  </Primitive.Root>
)
