/** A page with a list that grows and shrinks, such as networks or catalogs. */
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
  /** The iPhone has this list itself, and does not need Picco for it. */
  isHere?: boolean
  empty: string
  entries: ReadonlyArray<A>
  row: (entry: A) => { title: string; note?: string }
  onRemove: (entry: A) => Promise<unknown>
  form: { title: string; note?: string; fields: F; onSubmit: (values: Values<F>) => Promise<unknown> }
}) {
  const adding = createSheet()
  const list = () => (
    <Show when={props.entries.length > 0} fallback={<Notice title="Nothing Added" text={props.empty} />}>
      <Group note="Swipe left to delete.">
        <For each={props.entries}>
          {(entry) => <RemovableRow {...props.row(entry)} onRemove={() => props.onRemove(entry)} />}
        </For>
      </Group>
    </Show>
  )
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
      <Show when={props.isHere} fallback={<FromPicco>{list()}</FromPicco>}>
        {list()}
      </Show>
      <FormSheet
        controller={adding}
        title={props.form.title}
        note={props.form.note}
        fields={() => props.form.fields}
        onSubmit={(values) => props.form.onSubmit(values)}
      />
    </Page>
  )
}
