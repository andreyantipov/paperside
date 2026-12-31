import {
  AlertDialog,
  AlertDialogBackdrop,
  AlertDialogClose,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogTitle
} from "@ui-sdk/solid/alert-dialog"
import { css, cx } from "../../styled-system/css"
import { glass } from "./glass.ts"
import { Problem } from "./list.tsx"
import { capsuleButton } from "./page.tsx"
import { createWork } from "./work.ts"

const content = css(glass, {
  width: "min(320px, calc(100vw - 48px))",
  padding: "22px 14px 14px",
  borderRadius: "sheet",
  color: "label",
  transition: "opacity 0.2s, scale 0.3s token(easings.system)",
  "&:is([data-starting-style], [data-ending-style])": { opacity: "0", scale: "1.1" }
})
const backdrop = css({
  position: "fixed",
  inset: "0",
  background: "dim",
  transition: "opacity 0.2s",
  "&:is([data-starting-style], [data-ending-style])": { opacity: "0" }
})

/** The question before something is deleted for good. It closes when `onConfirm` succeeds. */
export function ConfirmDelete(props: {
  title: string
  text: string
  open: boolean
  onClose: () => void
  onConfirm: () => Promise<unknown>
}) {
  const work = createWork()
  return (
    <AlertDialog open={props.open} onOpenChange={(open) => open || props.onClose()}>
      <AlertDialogBackdrop class={backdrop} />
      <AlertDialogContent class={content}>
        <AlertDialogTitle class={css({ textStyle: "headline", paddingInline: "8px", overflowWrap: "anywhere" })}>
          {props.title}
        </AlertDialogTitle>
        <AlertDialogDescription class={css({ color: "secondary", padding: "6px 8px 18px" })}>
          {props.text}
        </AlertDialogDescription>
        <Problem text={work.error()} />
        <div class={css({ display: "grid", gridTemplateColumns: "1fr 1fr", gap: "8px" })}>
          <AlertDialogClose class={cx(capsuleButton, css({ paddingInline: "8px" }))}>Cancel</AlertDialogClose>
          <button
            class={css({
              minHeight: "50px",
              borderRadius: "full",
              textStyle: "headline",
              color: "red",
              background: "fill",
              cursor: "pointer",
              _active: { opacity: "0.6" },
              _disabled: { opacity: "0.4" }
            })}
            disabled={work.busy()}
            onClick={async () => {
              if (await work.start(() => props.onConfirm())) props.onClose()
            }}
          >
            Delete
          </button>
        </div>
      </AlertDialogContent>
    </AlertDialog>
  )
}
