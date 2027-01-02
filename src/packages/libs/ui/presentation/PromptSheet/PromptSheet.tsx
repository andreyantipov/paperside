import type { JSX } from "@solidjs/web"
import { Show, type ParentComponent } from "solid-js"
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

/** A sheet about one thing: a sign that moves while it goes on, what it is, and what to do. */
export const PromptSheet: ParentComponent<{
  controller: SheetController
  state?: PixelSignProps["state"]
  /** Takes the place of the sign. */
  picture?: JSX.Element | undefined
  title: string
  text?: string
  action?: Action | undefined
  /** Another way, for who cannot take the first one. */
  other?: Action | undefined
}> = (props) => (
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
            <Show when={props.picture} fallback={<PixelSign state={props.state ?? "working"} />}>
              {/* Read once: each time makes another one. */}
              {(picture) => picture()}
            </Show>
            <Primitive.Title class={styles.title}>{props.title}</Primitive.Title>
            <Show when={props.text}>
              <p class={styles.text}>{props.text}</p>
            </Show>
          </div>
          {props.children}
          <Show when={props.action ?? props.other}>
            <div class={styles.actions}>
              <Show when={props.action}>
                {(action) => (
                  <Button kind="prominent" disabled={action().disabled ?? false} onPress={() => action().onPress?.()}>
                    {action().title}
                  </Button>
                )}
              </Show>
              <Show when={props.other}>
                {(other) => (
                  <Button kind="plain" onPress={() => other().onPress?.()}>
                    {other().title}
                  </Button>
                )}
              </Show>
            </div>
          </Show>
        </>
      )}
    </Primitive.Content>
  </Primitive.Root>
)
