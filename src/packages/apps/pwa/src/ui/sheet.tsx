/** A sheet that slides up from the bottom and can be pulled down again. */
import type { JSX } from "@solidjs/web"
import { Drawer, DrawerBackdrop, DrawerClose, DrawerContent, DrawerTitle } from "@ui-sdk/solid/drawer"
import { Repeat, type ParentComponent } from "solid-js"
import { css } from "../../styled-system/css"
import { field } from "./controls.tsx"
import { confirmButton, roundButton } from "./glass.ts"
import { CloseIcon, DoneIcon } from "./icons.tsx"
import { Group, Problem, Row } from "./list.tsx"
import { createWork } from "./work.ts"

const content = css({
  width: "calc(100% - 16px)",
  maxWidth: "40rem",
  maxHeight: "calc(100dvh - env(safe-area-inset-top) - 24px)",
  margin: "0 auto 8px",
  overflowY: "auto",
  borderRadius: "sheet",
  color: "label",
  background: "sheet",
  boxShadow: "glass",
  outline: "none"
})

export const Sheet: ParentComponent<{
  title: string
  open: boolean
  onClose: () => void
  action?: JSX.Element
}> = (props) => (
  <Drawer open={props.open} onOpenChange={(open) => open || props.onClose()}>
    <DrawerBackdrop class={css({ position: "fixed", inset: "0", background: "dim" })} />
    <DrawerContent class={content} initialFocus="content">
      <div
        aria-hidden="true"
        class={css({ width: "36px", height: "5px", margin: "6px auto 0", borderRadius: "full", background: "tertiary" })}
      />
      <div
        class={css({
          display: "grid",
          gridTemplateColumns: "44px minmax(0, 1fr) 44px",
          alignItems: "center",
          gap: "12px",
          padding: "6px 16px 18px"
        })}
      >
        <DrawerClose class={roundButton} aria-label="Close">
          <CloseIcon />
        </DrawerClose>
        <DrawerTitle
          class={css({ textStyle: "headline", textAlign: "center", overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" })}
        >
          {props.title}
        </DrawerTitle>
        {props.action}
      </div>
      {props.children}
    </DrawerContent>
  </Drawer>
)

export interface Field {
  readonly name: string
  readonly label: string
  readonly type?: "password" | "url"
  readonly required?: boolean
  readonly value?: string
}

/** A sheet that asks for a few words and closes when `onSubmit` succeeds. */
export function FormSheet<const F extends ReadonlyArray<Field>>(props: {
  title: string
  fields: F
  note?: string
  open: boolean
  onClose: () => void
  onSubmit: (values: Record<F[number]["name"], string>) => Promise<unknown>
}) {
  const work = createWork()
  const id = `form-${props.title.replaceAll(" ", "-")}`
  return (
    <Sheet
      title={props.title}
      open={props.open}
      onClose={() => props.onClose()}
      action={
        <button class={confirmButton} form={id} aria-label="Done" disabled={work.busy()}>
          <DoneIcon />
        </button>
      }
    >
      <form
        id={id}
        onSubmit={async (event) => {
          event.preventDefault()
          const values = Object.fromEntries(new FormData(event.currentTarget)) as Record<F[number]["name"], string>
          if (await work.start(() => props.onSubmit(values))) props.onClose()
        }}
      >
        <Group {...(props.note ? { note: props.note } : {})}>
          <Repeat count={props.fields.length}>
            {(index) => (
              <Row label title={props.fields[index]!.label}>
                <input
                  class={field}
                  name={props.fields[index]!.name}
                  type={props.fields[index]!.type ?? "text"}
                  value={props.fields[index]!.value ?? ""}
                  required={props.fields[index]!.required ?? false}
                  placeholder={props.fields[index]!.required ? "Required" : "Optional"}
                  autocomplete="off"
                  autocapitalize="none"
                />
              </Row>
            )}
          </Repeat>
        </Group>
        <Problem text={work.error()} />
      </form>
    </Sheet>
  )
}
