/** The folders of the card that have books in them. */
import {
  ActionSheet,
  Button,
  createAlert,
  createSheet,
  DeleteAlert,
  DeleteIcon,
  FolderIcon,
  FormSheet,
  Group,
  Notice,
  Page,
  PlusIcon,
  RemovableRow,
  RenameIcon,
  Tile
} from "@paperside/ui"
import { useNavigate } from "@solidjs/router"
import { createMemo, For, Show } from "solid-js"
import { library } from "@pwa/companion/library.ts"
import { folderOf } from "@pwa/companion/paths.ts"
import { Connection } from "@pwa/companion/Connection.tsx"
import { addressOf, COLLECTIONS, LIBRARY } from "./addresses.ts"
import { allBooks, type Collection, collectionsOf } from "./items.ts"
import { freePathFor, pathFor } from "./names.ts"

export function Collections() {
  const navigate = useNavigate()
  const collections = createMemo(async () => collectionsOf(await allBooks()))
  const actions = createSheet<Collection>()
  const renaming = createSheet<Collection>()
  const deletion = createAlert<Collection>()
  const creation = createSheet()
  const askToDelete = (collection: Collection) => void deletion.open({ payload: collection })
  return (
    <Page
      title="Collections"
      back={LIBRARY}
      action={
        <>
          <Connection />
          <Button kind="round" label="New Collection" onPress={() => void creation.open()}>
            <PlusIcon />
          </Button>
        </>
      }
    >
      <Show
        when={collections().length > 0}
        fallback={<Notice icon={<FolderIcon />} title="No Collections" text="Tap + to make your first one." />}
      >
        <Group>
          <For each={collections()} keyed={(collection) => collection.path}>
            {(collection) => (
              <RemovableRow
                href={addressOf(COLLECTIONS, collection().path)}
                title={collection().name}
                note={folderOf(collection().path).slice(1) || undefined}
                icon={<Tile color="blue" children={<FolderIcon />} />}
                onHold={() => void actions.open({ payload: collection() })}
                onRemove={() => askToDelete(collection())}
              />
            )}
          </For>
        </Group>
      </Show>
      <ActionSheet
        controller={actions}
        title={(collection) => collection.name}
        actions={(collection) => [
          { title: "Rename", icon: RenameIcon, onPress: () => void renaming.open({ payload: collection }) }
        ]}
        destructive={(collection) => ({ title: "Delete", icon: DeleteIcon, onPress: () => askToDelete(collection) })}
      />
      <FormSheet
        controller={renaming}
        title="Rename"
        fields={(collection) => [{ name: "name", label: "Name", required: true, value: collection.name }]}
        onSubmit={async ({ name }, { path, name: before }) => {
          if (name.trim() !== before) await library.move(path, freePathFor(folderOf(path), name))
        }}
      />
      <DeleteAlert
        controller={deletion}
        title={({ name }) => `Delete “${name}”?`}
        text={() => "Everything in it will be deleted from all your devices."}
        onConfirm={({ path }) => library.remove(path)}
      />
      <FormSheet
        controller={creation}
        title="New Collection"
        fields={() => [{ name: "name", label: "Name", required: true }]}
        onSubmit={async ({ name }) => {
          const path = pathFor("", name)
          if (!library.hasFolder(path)) library.createFolder(freePathFor("", name))
          // It is listed only when it has a book.
          navigate(addressOf(COLLECTIONS, path))
        }}
      />
    </Page>
  )
}
