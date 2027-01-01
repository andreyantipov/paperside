import { For } from "solid-js"
import { buttonStyle } from "@ui/actions/Button/Button.style.ts"
import { TextField } from "@ui/input/TextField/TextField.tsx"
import { DoneIcon } from "@ui/layout/Icon/Icon.tsx"
import { Group, Row } from "@ui/layout/List/List.tsx"
import { Sheet, type SheetController } from "@ui/presentation/Sheet/Sheet.tsx"
import { Problem } from "@ui/status/Problem/Problem.tsx"
import * as Primitive from "./FormSheet.primitive.ts"
import { formSheetStyle } from "./FormSheet.style.ts"

const styles = formSheetStyle()
const done = buttonStyle({ kind: "confirm" })

export type Field = {
  readonly name: string
  readonly label: string
  readonly type?: "password" | "url"
  readonly required?: boolean
  readonly value?: string
}

export type Values<F extends ReadonlyArray<Field>> = Record<F[number]["name"], string>

/** A sheet that asks for a few words and closes when `onSubmit` succeeds. */
export function FormSheet<Item, const F extends ReadonlyArray<Field>>(props: {
  controller: SheetController<Item>
  title: string
  note?: string | undefined
  fields: (item: Item) => F
  onSubmit: (values: Values<F>, item: Item) => Promise<unknown>
}) {
  let form!: HTMLFormElement
  const id = () => `form-${props.title.replaceAll(" ", "-")}`
  return (
    <Sheet
      controller={props.controller}
      title={() => props.title}
      action={(item) => (
        <Primitive.Submit
          aria-label="Done"
          onClick={(event) => form.reportValidity() || event.preventDefault()}
          action={() => props.onSubmit(Object.fromEntries(new FormData(form)) as Values<F>, item)}
          render={(part, state) => (
            <>
              <button {...part} class={done.root} type="submit" form={id()}>
                <DoneIcon />
              </button>
              <div class={styles.problem}>
                <Problem error={state.error} />
              </div>
            </>
          )}
        />
      )}
    >
      {(item) => (
        // The return key presses the button above, which does the work.
        <form ref={form} id={id()} onSubmit={(event) => event.preventDefault()}>
          <Group note={props.note}>
            <For each={props.fields(item) as ReadonlyArray<Field>}>
              {(field) => (
                <Row label title={field.label}>
                  <TextField
                    name={field.name}
                    type={field.type ?? "text"}
                    value={field.value ?? ""}
                    required={field.required ?? false}
                    placeholder={field.required ? "Required" : "Optional"}
                  />
                </Row>
              )}
            </For>
          </Group>
        </form>
      )}
    </Sheet>
  )
}
