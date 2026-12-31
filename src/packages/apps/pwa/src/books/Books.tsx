import {
  ActionSheet,
  BookIcon,
  BooksIcon,
  Button,
  createAlert,
  createSheet,
  DeleteAlert,
  DeleteIcon,
  Detail,
  FileIcon,
  FolderIcon,
  FormSheet,
  Group,
  Menu,
  NewFolderIcon,
  Notice,
  Page,
  PlusIcon,
  Progress,
  RenameIcon,
  Row,
  SaveIcon,
  SendIcon,
  Tile
} from "@paperside/ui"
import { useLocation, useNavigate, useParams } from "@solidjs/router"
import { createMemo, For, refresh, Show } from "solid-js"
import { canRead, folderOf, nameOf, transfer, type Upload } from "@pwa/companion/uploads.ts"
import { iphone } from "@pwa/iphone/store.ts"
import { fileUrl, picco, run } from "@pwa/picco/picco.ts"
import { away } from "@pwa/picco/presence.ts"
import { Reader } from "@pwa/reader/Reader.tsx"
import { type Item, itemsIn } from "./items.ts"

const sizeOf = (bytes: number) =>
  bytes < 1e6 ? `${Math.max(1, Math.round(bytes / 1e3))} KB` : `${(bytes / 1e6).toFixed(1)} MB`
const formats = [".epub", ".xtc", ".xtch", ".txt", ".md"]
const isBook = (name: string) => formats.some((format) => name.toLowerCase().endsWith(format))
const pageOf = (path: string) => `/books${path.split("/").map(encodeURIComponent).join("/")}`

/** A folder, or a book from it with `?read` after its address. */
export function Shelf() {
  const params = useParams()
  const location = useLocation()
  const path = () => `/${params["folder"]}`
  return (
    <Show when={location.query["read"] !== undefined} fallback={<Books />}>
      <Reader path={path()} back={pageOf(folderOf(path()))} />
    </Show>
  )
}

/** The files of one folder. The card itself is "", and a folder in it is "/Name". */
function Books() {
  const params = useParams()
  const navigate = useNavigate()
  const path = createMemo(() => (params["folder"] ? `/${params["folder"]}` : ""))
  const parent = () => pageOf(folderOf(path()))
  const items = createMemo(() => {
    transfer.arrivals()
    return itemsIn(path(), away())
  })
  const reload = () => refresh(items)
  /** Without Picco they are in the list, and wait. One that failed is also shown at the top, if its folder is gone. */
  const uploads = () =>
    transfer.uploads.filter(
      (upload) =>
        (upload.error || !away()) && (folderOf(upload.path) === path() || (upload.error !== "" && path() === ""))
    )
  const actions = createSheet<Item>()
  const renaming = createSheet<Item>()
  const deletion = createAlert<Item>()
  const newFolder = createSheet()
  const folderDeletion = createAlert()
  const at = (item: Item) => `${path()}/${item.name}`
  const showActions = (item: Item) => void actions.open({ payload: item })
  const rename = async (item: Item, name: string) => {
    const to = `${path()}/${name}`
    await run(picco.move(at(item), to))
    await iphone.move(at(item), to)
    reload()
  }
  const remove = async (item: Item) => {
    if (item.waiting) return transfer.dismiss(at(item))
    await run(item.folder ? picco.removeFolder(at(item)) : picco.removeFile(at(item)))
    await iphone.remove(at(item))
    reload()
  }
  const forget = async (item: Item) => {
    await iphone.dropBook(at(item))
    reload()
  }
  let picker!: HTMLInputElement

  return (
    <Page
      title={path().split("/").pop() || "Books"}
      back={path() === "" ? undefined : parent()}
      action={
        <Menu
          label="Add"
          icon={<PlusIcon />}
          items={[
            { title: "Add Books", icon: SendIcon, onSelect: () => picker.click() },
            ...(away() ? [] : [{ title: "New Folder", icon: NewFolderIcon, onSelect: () => void newFolder.open() }])
          ]}
        />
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
      <Show when={uploads().length > 0}>
        <Group title="Sending">
          <For each={uploads()}>
            {(upload) => (
              <UploadRow
                upload={upload}
                onStart={() => transfer.start(upload.path, upload.exists)}
                onDismiss={() => void transfer.dismiss(upload.path)}
              />
            )}
          </For>
        </Group>
      </Show>

      <Show
        when={items().length > 0}
        fallback={
          <Show
            when={path() !== "" && !away()}
            fallback={
              <Notice
                icon={<BooksIcon />}
                title={away() ? "Picco Is Away" : "No Books"}
                text={
                  away()
                    ? "Books that you open or add stay on this iPhone, and can be read without Picco."
                    : "Tap + to add books to Picco."
                }
              />
            }
          >
            <Notice icon={<FolderIcon />} title="Empty Folder" text="Tap + to add books to this folder.">
              <Button onPress={() => void folderDeletion.open()}>Delete Folder</Button>
            </Notice>
          </Show>
        }
      >
        <Group
          title={away() ? "On This iPhone" : ""}
          note={away() ? "Picco is away. New books go to it when it is back." : undefined}
        >
          <For each={items()}>
            {(item) =>
              item.folder ? (
                <Row
                  href={pageOf(at(item))}
                  title={item.name}
                  icon={<FileTile item={item} />}
                  onHold={() => away() || showActions(item)}
                />
              ) : (
                <Row
                  title={item.name}
                  icon={<FileTile item={item} />}
                  onPress={() => (canRead(item.name) ? navigate(`${pageOf(at(item))}?read`) : showActions(item))}
                  onHold={() => showActions(item)}
                >
                  <Detail text={item.waiting ? "Not Sent" : sizeOf(item.size)} />
                </Row>
              )
            }
          </For>
        </Group>
      </Show>

      <ActionSheet
        controller={actions}
        title={(item) => item.name}
        actions={(item) =>
          away()
            ? []
            : [
                ...(item.folder
                  ? []
                  : [{ title: "Save to Files", icon: SaveIcon, href: fileUrl(at(item)), download: item.name }]),
                { title: "Rename", icon: RenameIcon, onPress: () => void renaming.open({ payload: item }) },
                ...(item.kept
                  ? [{ title: "Remove from iPhone", icon: DeleteIcon, onPress: () => void forget(item) }]
                  : [])
              ]
        }
        destructive={(item) =>
          away() && !item.waiting
            ? { title: "Remove from iPhone", icon: DeleteIcon, onPress: () => void forget(item) }
            : { title: "Delete", icon: DeleteIcon, onPress: () => void deletion.open({ payload: item }) }
        }
      />
      <FormSheet
        controller={renaming}
        title="Rename"
        fields={(item) => [{ name: "name", label: "Name", required: true, value: item.name }]}
        onSubmit={({ name }, item) => rename(item, name.trim())}
      />
      <DeleteAlert
        controller={deletion}
        title={(item) => `Delete “${item.name}”?`}
        text={(item) =>
          item.waiting
            ? "Picco does not have it yet."
            : item.folder
              ? "All books in it will be gone from Picco too."
              : "It will be gone from Picco and from this iPhone."
        }
        onConfirm={remove}
      />
      <FormSheet
        controller={newFolder}
        title="New Folder"
        fields={() => [{ name: "name", label: "Name", required: true }]}
        onSubmit={({ name }) => run(picco.createFolder(`${path()}/${name.trim()}`)).then(reload)}
      />
      <DeleteAlert
        controller={folderDeletion}
        title={() => "Delete this folder?"}
        text={() => "It is empty, so no books will be lost."}
        onConfirm={() => run(picco.removeFile(path())).then(() => navigate(parent()))}
      />
    </Page>
  )
}

const FileTile = (props: { item: Item }) => (
  <Tile color={props.item.folder ? "blue" : isBook(props.item.name) ? "orange" : "gray"}>
    {props.item.folder ? <FolderIcon /> : isBook(props.item.name) ? <BookIcon /> : <FileIcon />}
  </Tile>
)

const UploadRow = (props: { upload: Upload; onStart: () => void; onDismiss: () => void }) => (
  <Row title={nameOf(props.upload.path)} error={props.upload.error}>
    <Show
      when={props.upload.error}
      fallback={<Progress label={nameOf(props.upload.path)} value={props.upload.progress} />}
    >
      <Button kind="small" onPress={() => props.onStart()}>
        {props.upload.exists ? "Replace" : "Try Again"}
      </Button>
      <Button kind="small" onPress={() => props.onDismiss()}>
        Skip
      </Button>
    </Show>
  </Row>
)
