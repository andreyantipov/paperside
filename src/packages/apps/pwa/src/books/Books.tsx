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
  DotsIcon,
  FolderIcon,
  FormSheet,
  GridIcon,
  Group,
  Jacket,
  Menu,
  Notice,
  Page,
  PlusIcon,
  RemovableRow,
  RenameIcon,
  Row,
  RowsIcon,
  SaveIcon
} from "@paperside/ui"
import type { JSX } from "@solidjs/web"
import { useLocation, useNavigate, useParams } from "@solidjs/router"
import { createMemo, createSignal, For, Show } from "solid-js"
import { library } from "@pwa/companion/library.ts"
import { canRead, folderOf, formats, nameOf } from "@pwa/companion/paths.ts"
import { arrivedPlaces, placeIn } from "@pwa/companion/places.ts"
import { Connection } from "@pwa/companion/Connection.tsx"
import { transfer } from "@pwa/companion/uploads.ts"
import { partOf } from "@pwa/companion/downloads.ts"
import { near } from "@pwa/picco/presence.ts"
import { iphone } from "@pwa/iphone/store.ts"
import { Reader } from "@pwa/reader/Reader.tsx"
import { createLater } from "@pwa/later.ts"
import { movingBook } from "@pwa/turn.ts"
import { addressOf, COLLECTIONS, LIBRARY } from "./addresses.ts"
import { Collections } from "./Collections.tsx"
import { coverOf, readUntil } from "./covers.ts"
import { allBooks, type Item } from "./items.ts"
import { freePathFor } from "./names.ts"

const [asRows, setAsRows] = createSignal(localStorage.getItem("view") === "rows")
const VIEWS = [
  { value: "covers", title: "Covers", icon: GridIcon },
  { value: "rows", title: "List", icon: RowsIcon }
]
const changeView = (view: string) => {
  localStorage.setItem("view", view)
  setAsRows(view === "rows")
}

/** The iPhone offers other apps for it, and its files. */
const share = async ({ path, name }: Item) => {
  const book = await iphone.book(path)
  if (!book) return
  const file = new File([await book.file.arrayBuffer()], name, { type: book.file.type || "application/epub+zip" })
  // Who changes their mind has not done anything wrong.
  await navigator.share({ files: [file] }).catch(() => {})
}

/** The library or a collection, and over it a book from it with `?read` after its address. */
export function Shelf(props: { page: typeof LIBRARY | typeof COLLECTIONS }) {
  const params = useParams()
  const location = useLocation()
  const path = createMemo(() => (params["path"] ? `/${params["path"]}` : ""))
  const reads = () => location.query["read"] !== undefined
  const collection = createMemo(() => (props.page === LIBRARY ? undefined : reads() ? folderOf(path()) : path()))
  return (
    <>
      <Show when={collection() !== ""} fallback={<Collections />}>
        <Books collection={collection()} covered={reads()} />
      </Show>
      <Show when={reads()}>
        <Reader path={path()} back={addressOf(props.page, collection() ?? "")} />
      </Show>
    </>
  )
}

/** The books of a collection, or without one all that there are. */
function Books(props: { collection: string | undefined; covered: boolean }) {
  const navigate = useNavigate()
  const books = createMemo(allBooks)
  const files = () =>
    props.collection === undefined ? books() : books().filter(({ path }) => folderOf(path) === props.collection)
  const pageOf = (path: string) => addressOf(props.collection === undefined ? LIBRARY : COLLECTIONS, path)
  /** Also those of other folders, since nobody would look for them there. */
  const failed = () => transfer.uploads.filter((upload) => upload.error)
  const actions = createSheet<Item>()
  const renaming = createSheet<Item>()
  const deletion = createAlert<Item>()
  const showActions = (item: Item) => void actions.open({ payload: item })
  const askToDelete = (item: Item) => void deletion.open({ payload: item })
  const open = (item: Item) => (canRead(item.name) ? navigate(`${pageOf(item.path)}?read`) : showActions(item))
  let picker!: HTMLInputElement

  return (
    <Page
      title={props.collection === undefined ? "Books" : nameOf(props.collection)}
      covered={props.covered}
      back={props.collection === undefined ? undefined : COLLECTIONS}
      action={
        <>
          <Menu
            label="View Options"
            icon={<DotsIcon />}
            choices={{ all: VIEWS, value: asRows() ? "rows" : "covers", onChange: changeView }}
            items={
              props.collection === undefined
                ? [{ title: "Collections", icon: FolderIcon, onSelect: () => navigate(COLLECTIONS) }]
                : []
            }
          />
          <Connection />
          <Button kind="round" label="Add Books" onPress={() => picker.click()}>
            <PlusIcon />
          </Button>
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
          void transfer.add([...(event.currentTarget.files ?? [])], props.collection ?? "")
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
        when={files().length > 0}
        fallback={
          <Show
            when={props.collection !== undefined}
            fallback={<Notice icon={<BooksIcon />} title="No Books" text="Tap + to add your first one." />}
          >
            <Notice icon={<FolderIcon />} title="Empty Collection" text="Tap + to add books to it." />
          </Show>
        }
      >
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
                        arrived={partOf(item().path)}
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

      <ActionSheet
        controller={actions}
        title={(item) => item.name}
        actions={(item) => [
          ...(item.here ? [{ title: "Share", icon: SaveIcon, onPress: () => void share(item) }] : []),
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
          const to = freePathFor(folderOf(item.path), name)
          await (item.waiting ? transfer.rename(item.path, to) : library.move(item.path, to))
        }}
      />
      <DeleteAlert
        controller={deletion}
        title={(item) => `Delete “${item.name}”?`}
        text={() => "This book will be deleted from all your devices."}
        onConfirm={(item) => (item.waiting ? transfer.dismiss(item.path) : library.remove(item.path))}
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
  const cover = createLater(() => coverOf(props.item.path, props.item.size, props.item.here))
  const place = createLater(() => {
    arrivedPlaces()
    return placeIn(props.item.path)
  })
  const name = () => nameWithout(props.item.name)
  const note = () => {
    const [at, book] = [place(), cover()]
    return at && book ? `${Math.round(readUntil(at, book.chapters) * 100)}%` : undefined
  }
  return props.children({
    get title() {
      return cover()?.title || name()
    },
    get author() {
      return cover()?.author
    },
    get picture() {
      return cover()?.picture
    },
    get note() {
      return note()
    }
  })
}
