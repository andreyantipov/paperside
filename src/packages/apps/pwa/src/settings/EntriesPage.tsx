/** A page with a list on the reader that grows and shrinks: networks or catalogs. */
import {
  Button,
  createSheet,
  FormSheet,
  Group,
  Notice,
  Page,
  PlusIcon,
  RemovableRow,
  type Field,
  type Values
} from "@paperside/ui"
import { For, Show } from "solid-js"
import { Connection } from "@pwa/companion/Connection.tsx"
import { FromPicco } from "./FromPicco.tsx"

export function EntriesPage<A, const F extends ReadonlyArray<Field>>(props: {
  title: string
  back: string
  empty: string
  entries: ReadonlyArray<A>
  row: (entry: A) => { title: string; note?: string }
  onRemove: (entry: A) => Promise<unknown>
  form: { title: string; fields: F; onSubmit: (values: Values<F>) => Promise<unknown> }
}) {
  const adding = createSheet()
  return (
    <Page
      title={props.title}
      back={props.back}
      action={
        <>
          <Connection />
          <Button kind="round" label={props.form.title} onPress={() => void adding.open()}>
            <PlusIcon />
          </Button>
        </>
      }
    >
      <FromPicco>
        <Show when={props.entries.length > 0} fallback={<Notice title="Nothing Added" text={props.empty} />}>
          <Group note="Swipe left to delete.">
            <For each={props.entries}>
              {(entry) => <RemovableRow {...props.row(entry)} onRemove={() => props.onRemove(entry)} />}
            </For>
          </Group>
        </Show>
      </FromPicco>
      <FormSheet
        controller={adding}
        title={props.form.title}
        fields={() => props.form.fields}
        onSubmit={(values) => props.form.onSubmit(values)}
      />
    </Page>
  )
}
