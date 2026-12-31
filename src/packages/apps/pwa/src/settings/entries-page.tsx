/** A page with a list on the reader that grows and shrinks: networks or catalogs. */
import { Button, createWork, FormSheet, Group, Notice, Page, PlusIcon, Problem, RemovableRow, type Field, type Values } from "@paperside/ui"
import { createMemo, createSignal, For, refresh, Show } from "solid-js"

export function EntriesPage<A, const F extends ReadonlyArray<Field>>(props: {
  title: string
  empty: string
  load: () => Promise<ReadonlyArray<A>>
  row: (entry: A) => { title: string; note?: string }
  onRemove: (entry: A) => Promise<unknown>
  form: { title: string; fields: F; onSubmit: (values: Values<F>) => Promise<unknown> }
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
        <Button kind="round" label={props.form.title} onPress={() => setAdding(true)}>
          <PlusIcon />
        </Button>
      }
    >
      <Show when={entries().length > 0} fallback={<Notice title="Nothing Added" text={props.empty} />}>
        <Group note="Swipe left to delete.">
          <For each={entries()}>
            {(entry) => (
              <RemovableRow
                {...props.row(entry)}
                onRemove={() => removal.start(() => props.onRemove(entry)).then(reload)}
              />
            )}
          </For>
        </Group>
        <Problem text={removal.error()} />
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
