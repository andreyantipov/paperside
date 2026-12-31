import { Repeat } from "solid-js"
import { Button } from "../../actions/Button/button.tsx"
import { DoneIcon } from "../../layout/Icon/icon.tsx"
import { Group, Problem, Row } from "../../layout/List/list.tsx"
import { Sheet } from "../Sheet/sheet.tsx"
import { TextField } from "../../input/TextField/text-field.tsx"
import { createWork } from "../../work.ts"

export interface Field {
  readonly name: string
  readonly label: string
  readonly type?: "password" | "url"
  readonly required?: boolean
  readonly value?: string
}

export type Values<F extends ReadonlyArray<Field>> = Record<F[number]["name"], string>

/** A sheet that asks for a few words and closes when `onSubmit` succeeds. */
export function FormSheet<const F extends ReadonlyArray<Field>>(props: {
  title: string
  fields: F
  open: boolean
  onClose: () => void
  onSubmit: (values: Values<F>) => Promise<unknown>
}) {
  const work = createWork()
  const id = () => `form-${props.title.replaceAll(" ", "-")}`
  return (
    <Sheet
      title={props.title}
      open={props.open}
      onClose={() => props.onClose()}
      action={
        <Button kind="confirm" label="Done" submits={id()} disabled={work.busy()}>
          <DoneIcon />
        </Button>
      }
    >
      <form
        id={id()}
        onSubmit={async (event) => {
          event.preventDefault()
          const values = Object.fromEntries(new FormData(event.currentTarget)) as Values<F>
          if (await work.start(() => props.onSubmit(values))) props.onClose()
        }}
      >
        <Group>
          <Repeat count={props.fields.length}>
            {(index) => (
              <Row label title={props.fields[index]!.label}>
                <TextField
                  name={props.fields[index]!.name}
                  type={props.fields[index]!.type ?? "text"}
                  value={props.fields[index]!.value ?? ""}
                  required={props.fields[index]!.required ?? false}
                  placeholder={props.fields[index]!.required ? "Required" : "Optional"}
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
