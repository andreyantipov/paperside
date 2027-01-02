import { Show } from "solid-js"
import { Button, type ButtonProps } from "@ui/actions/Button/Button.tsx"
import { buttonStyle } from "@ui/actions/Button/Button.style.ts"
import { CloseIcon } from "@ui/layout/Icon/Icon.tsx"
import * as Primitive from "@ui/presentation/Sheet/Sheet.primitive.ts"
import { sheetStyle } from "@ui/presentation/Sheet/Sheet.style.ts"
import type { SheetController } from "@ui/presentation/Sheet/Sheet.tsx"
import { PixelSign, type PixelSignProps } from "@ui/status/PixelSign/PixelSign.tsx"
import { promptSheetStyle } from "./PromptSheet.style.ts"

const sheet = sheetStyle()
const styles = promptSheetStyle()
const close = buttonStyle({ kind: "round" })

type Action = { readonly title: string } & Pick<ButtonProps, "disabled" | "onPress">

/** A sheet about one thing that goes on: a sign that moves, what it is, and what to do. */
export const PromptSheet = (props: {
  controller: SheetController
  state: PixelSignProps["state"]
  title: string
  text: string
  action: Action
  /** Another way, for who cannot take the first one. */
  other?: Action | undefined
}) => (
  <Primitive.Root controller={props.controller}>
    <Primitive.Backdrop class={sheet.backdrop} />
    <Primitive.Content<undefined> class={sheet.content} initialFocus="content">
      {() => (
        <>
          <div class={sheet.grip} aria-hidden="true" />
          <div class={styles.close}>
            <Primitive.Close class={close.root} aria-label="Close">
              <CloseIcon />
            </Primitive.Close>
          </div>
          <div class={styles.body} aria-live="polite">
            <PixelSign state={props.state} />
            <Primitive.Title class={styles.title}>{props.title}</Primitive.Title>
            <p class={styles.text}>{props.text}</p>
          </div>
          <div class={styles.actions}>
            <Button kind="prominent" disabled={props.action.disabled ?? false} onPress={() => props.action.onPress?.()}>
              {props.action.title}
            </Button>
            <Show when={props.other}>
              {(other) => (
                <Button kind="plain" onPress={() => other().onPress?.()}>
                  {other().title}
                </Button>
              )}
            </Show>
          </div>
        </>
      )}
    </Primitive.Content>
  </Primitive.Root>
)
