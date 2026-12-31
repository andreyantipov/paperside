import { Repeat, type ParentComponent } from "solid-js"
import { createWork, Group, Problem } from "../ui/ui.tsx"

export interface Field {
  readonly name: string
  readonly label: string
  readonly type?: "password" | "url"
  readonly required?: boolean
}

/** A form that adds one entry to a list on the reader. */
export function EntryForm<const F extends ReadonlyArray<Field>>(props: {
  title: string
  fields: F
  onSubmit: (values: Record<F[number]["name"], string>) => Promise<unknown>
}) {
  const work = createWork()
  return (
    <form
      onSubmit={async (event) => {
        event.preventDefault()
        const form = event.currentTarget
        const values = Object.fromEntries(new FormData(form)) as Record<F[number]["name"], string>
        if (await work.start(() => props.onSubmit(values))) form.reset()
      }}
    >
      <Group title={props.title}>
        <Repeat count={props.fields.length}>
          {(index) => (
            <label class="row">
              <span class="name">{props.fields[index]!.label}</span>
              <input
                name={props.fields[index]!.name}
                type={props.fields[index]!.type ?? "text"}
                required={props.fields[index]!.required ?? false}
                placeholder={props.fields[index]!.required ? "Required" : "Optional"}
                autocomplete="off"
                autocapitalize="none"
              />
            </label>
          )}
        </Repeat>
      </Group>
      <Problem text={work.error()} />
      <button class="wide main" disabled={work.busy()}>
        Add
      </button>
    </form>
  )
}

/** One entry of such a list. */
export const EntryRow: ParentComponent<{ onRemove: () => Promise<unknown> }> = (props) => {
  const work = createWork()
  return (
    <>
      <div class="row">
        <span class="name">{props.children}</span>
        <button class="danger" disabled={work.busy()} onClick={() => work.start(() => props.onRemove())}>
          Remove
        </button>
      </div>
      <Problem text={work.error()} />
    </>
  )
}
