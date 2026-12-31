import {
  ActionSheet,
  BooksIcon,
  Button,
  Cover,
  Covers,
  createAlert,
  createSheet,
  DeleteAlert,
  DeleteIcon,
  Detail,
  FolderIcon,
  FormSheet,
  GridIcon,
  Group,
  Jacket,
  Menu,
  NewFolderIcon,
  Notice,
  Page,
  PlusIcon,
  RemovableRow,
  RenameIcon,
  Row,
  RowsIcon,
  SaveIcon,
  SendIcon,
  SyncIcon,
  Tile
} from "@paperside/ui"
import type { JSX } from "@solidjs/web"
import { useLocation, useNavigate, useParams } from "@solidjs/router"
import { createMemo, createSignal, For, Loading, Show } from "solid-js"
import { sync } from "@pwa/companion/companion.ts"
import { library } from "@pwa/companion/library.ts"
import { canRead, folderOf, nameOf } from "@pwa/companion/paths.ts"
import { arrivedPlaces, placeIn } from "@pwa/companion/places.ts"
import { syncState } from "@pwa/companion/state.ts"
import { transfer } from "@pwa/companion/uploads.ts"
import { fileUrl } from "@pwa/picco/picco.ts"
import { near } from "@pwa/picco/presence.ts"
import { Reader } from "@pwa/reader/Reader.tsx"
import { movingBook } from "@pwa/turn.ts"
import { coverOf, readUntil } from "./covers.ts"
import { type Item, itemsIn } from "./items.ts"

const formats = [".epub", ".xtc", ".xtch", ".txt", ".md"]
const pageOf = (path: string) => `/books${path.split("/").map(encodeURIComponent).join("/")}`

/** The name that somebody has typed, if the card can have it in this folder. */
const checked = (folder: string, name: string) => {
  const path = `${folder}/${name.trim()}`
  if (/^\.|[\\/:*?"<>|]|\.$/.test(name.trim())) throw new Error("This name cannot be used.")
  if (library.has(path)) throw new Error("This name is taken.")
  return path
}

const [asRows, setAsRows] = createSignal(localStorage.getItem("view") === "rows")
const changeView = () => {
  localStorage.setItem("view", asRows() ? "covers" : "rows")
  setAsRows((rows) => !rows)
}

/** A folder, and over it a book from it with `?read` after its address. */
export function Shelf() {
  const params = useParams()
  const location = useLocation()
  const path = createMemo(() => (params["folder"] ? `/${params["folder"]}` : ""))
  const reads = () => location.query["read"] !== undefined
  const folder = createMemo(() => (reads() ? folderOf(path()) : path()))
  return (
    <>
      <Books path={folder()} covered={reads()} />
      <Show when={reads()}>
        <Reader path={path()} back={pageOf(folder())} />
      </Show>
    </>
  )
}

/** The files of one folder. The card itself is "", and a folder in it is "/Name". */
function Books(props: { path: string; covered: boolean }) {
  const navigate = useNavigate()
  const path = () => props.path
  const parent = () => pageOf(folderOf(path()))
  const items = createMemo(() => itemsIn(path()))
  const folders = () => items().filter((item) => item.folder)
  const files = () => items().filter((item) => !item.folder)
  /** Also those of other folders, since nobody would look for them there. */
  const failed = () => transfer.uploads.filter((upload) => upload.error)
  const actions = createSheet<Item>()
  const renaming = createSheet<Item>()
  const deletion = createAlert<Item>()
  const newFolder = createSheet()
  const showActions = (item: Item) => void actions.open({ payload: item })
  const askToDelete = (item: Item) => void deletion.open({ payload: item })
  const open = (item: Item) => (canRead(item.name) ? navigate(`${pageOf(item.path)}?read`) : showActions(item))
  let picker!: HTMLInputElement

  return (
    <Page
      title={nameOf(path()) || "Library"}
      note={syncState()}
      covered={props.covered}
      back={path() === "" ? undefined : parent()}
      action={
        <>
          <Button kind="round" label="Sync" busy={sync.asked()} onPress={() => void sync.start()}>
            <SyncIcon />
          </Button>
          <Menu
            label="Add"
            icon={<PlusIcon />}
            items={[
              { title: "Add Books", icon: SendIcon, onSelect: () => picker.click() },
              { title: "New Folder", icon: NewFolderIcon, onSelect: () => void newFolder.open() },
              asRows()
                ? { title: "Show as Covers", icon: GridIcon, onSelect: changeView }
                : { title: "Show as List", icon: RowsIcon, onSelect: changeView }
            ]}
          />
        </>
      }
    >
      <input
        ref={picker}
        type="file"
        multiple
        // With the formats named, the iPhone opens Files at once and does not offer photos first.
        accept={formats.join()}
        hidden
        aria-label="Books to add"
        onChange={(event) => {
          void transfer.add([...(event.currentTarget.files ?? [])], path())
          event.currentTarget.value = ""
        }}
      />
      <Show when={failed().length > 0}>
        <Group>
          <For each={failed()}>
            {(upload) => (
              <Row title={nameOf(upload.path)} error={upload.error}>
                <Button kind="small" onPress={() => void transfer.start(upload.path)}>
                  Try Again
                </Button>
                <Button kind="small" onPress={() => void transfer.dismiss(upload.path)}>
                  Skip
                </Button>
              </Row>
            )}
          </For>
        </Group>
      </Show>

      <Show
        when={items().length > 0}
        fallback={
          <Show
            when={path() !== ""}
            fallback={<Notice icon={<BooksIcon />} title="No Books" text="Tap + to add your first one." />}
          >
            <Notice icon={<FolderIcon />} title="Empty Folder" text="Tap + to add books to this folder." />
          </Show>
        }
      >
        <Show when={folders().length > 0}>
          <Group>
            <For each={folders()} keyed={(item) => item.path}>
              {(item) => (
                <RemovableRow
                  href={pageOf(item().path)}
                  title={item().name}
                  icon={<Tile color="blue" children={<FolderIcon />} />}
                  onHold={() => showActions(item())}
                  onRemove={() => askToDelete(item())}
                />
              )}
            </For>
          </Group>
        </Show>
        <Show when={files().length > 0}>
          <Show
            when={asRows()}
            fallback={
              <Covers>
                <For each={files()} keyed={(item) => item.path}>
                  {(item) => (
                    <Described item={item()}>
                      {(book) => (
                        <Cover
                          {...book}
                          opens={movingBook() === pageOf(item().path)}
                          remote={canRead(item().name) && !item().here}
                          onPress={() => open(item())}
                          onMore={() => showActions(item())}
                        />
                      )}
                    </Described>
                  )}
                </For>
              </Covers>
            }
          >
            <Group>
              <For each={files()} keyed={(item) => item.path}>
                {(item) => (
                  <Described item={item()}>
                    {(book) => (
                      <RemovableRow
                        title={book.title}
                        note={book.author}
                        icon={
                          <Jacket
                            small
                            title={book.title}
                            picture={book.picture}
                            opens={movingBook() === pageOf(item().path)}
                          />
                        }
                        onPress={() => open(item())}
                        onHold={() => showActions(item())}
                        onRemove={() => askToDelete(item())}
                      >
                        <Show when={book.note}>{(note) => <Detail text={note()} />}</Show>
                      </RemovableRow>
                    )}
                  </Described>
                )}
              </For>
            </Group>
          </Show>
        </Show>
      </Show>

      <ActionSheet
        controller={actions}
        title={(item) => item.name}
        actions={(item) => [
          ...(near() && !item.folder && !item.waiting
            ? [{ title: "Save to Files", icon: SaveIcon, href: fileUrl(item.path), download: item.name }]
            : []),
          { title: "Rename", icon: RenameIcon, onPress: () => void renaming.open({ payload: item }) }
        ]}
        destructive={(item) => ({ title: "Delete", icon: DeleteIcon, onPress: () => askToDelete(item) })}
      />
      <FormSheet
        controller={renaming}
        title="Rename"
        fields={(item) => [{ name: "name", label: "Name", required: true, value: item.name }]}
        onSubmit={async ({ name }, item) => {
          if (name.trim() === item.name) return
          const to = checked(path(), name)
          await (item.waiting ? transfer.rename(item.path, to) : library.move(item.path, to))
        }}
      />
      <DeleteAlert
        controller={deletion}
        title={(item) => `Delete “${item.name}”?`}
        text={(item) => `${item.folder ? "All books in it" : "This book"} will be deleted from all your devices.`}
        onConfirm={(item) => (item.waiting ? transfer.dismiss(item.path) : library.remove(item.path))}
      />
      <FormSheet
        controller={newFolder}
        title="New Folder"
        fields={() => [{ name: "name", label: "Name", required: true }]}
        onSubmit={async ({ name }) => library.createFolder(checked(path(), name))}
      />
    </Page>
  )
}

const nameWithout = (name: string) => name.replace(/\.[^.]+$/, "")

type Description = {
  readonly title: string
  readonly author?: string | undefined
  readonly picture?: string | undefined
  readonly note?: string | undefined
}

/** What a book says about itself, as soon as it is known. Until then there is its name. */
const Described = (props: { item: Item; children: (book: Description) => JSX.Element }) => {
  const cover = createMemo(() => coverOf(props.item.path, props.item.size, props.item.here))
  const place = createMemo(() => {
    arrivedPlaces()
    return placeIn(props.item.path)
  })
  const name = () => nameWithout(props.item.name)
  const note = () => {
    const [at, book] = [place(), cover()]
    return at && book ? `${Math.round(readUntil(at, book.chapters) * 100)}%` : undefined
  }
  return (
    <Loading fallback={props.children({ title: name() })}>
      {props.children({
        title: cover()?.title || name(),
        author: cover()?.author,
        picture: cover()?.picture,
        note: note()
      })}
    </Loading>
  )
}
