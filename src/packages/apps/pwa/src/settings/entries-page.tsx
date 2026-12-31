/** A page with a list on the reader that grows and shrinks: networks or catalogs. */
import { createMemo, createSignal, For, refresh, Show } from "solid-js"
import { roundButton } from "../ui/glass.ts"
import { PlusIcon } from "../ui/icons.tsx"
import { Group, RemovableRow } from "../ui/list.tsx"
import { Notice, Page } from "../ui/page.tsx"
import { FormSheet, type Field } from "../ui/sheet.tsx"
import { createWork } from "../ui/work.ts"

export function EntriesPage<A, const F extends ReadonlyArray<Field>>(props: {
  title: string
  empty: string
  load: () => Promise<ReadonlyArray<A>>
  row: (entry: A) => { title: string; note?: string }
  onRemove: (entry: A) => Promise<unknown>
  form: { title: string; fields: F; onSubmit: (values: Record<F[number]["name"], string>) => Promise<unknown> }
}) {
  const entries = createMemo(() => props.load())
  const reload = () => refresh(entries)
  const [adding, setAdding] = createSignal(false)
  const removal = createWork()
  return (
    <Page
      title={props.title}
      back="/settings"
      action={
        <button class={roundButton} aria-label={props.form.title} onClick={() => setAdding(true)}>
          <PlusIcon />
        </button>
      }
    >
      <Show when={entries().length > 0} fallback={<Notice title="Nothing Added" text={props.empty} />}>
        <Group note={removal.error() || "Swipe left to delete."}>
          <For each={entries()}>
            {(entry) => (
              <RemovableRow
                {...props.row(entry)}
                disabled={removal.busy()}
                onRemove={() => removal.start(() => props.onRemove(entry)).then(reload)}
              />
            )}
          </For>
        </Group>
      </Show>
      <FormSheet
        title={props.form.title}
        fields={props.form.fields}
        open={adding()}
        onClose={() => setAdding(false)}
        onSubmit={(values) => props.form.onSubmit(values).then(reload)}
      />
    </Page>
  )
}
