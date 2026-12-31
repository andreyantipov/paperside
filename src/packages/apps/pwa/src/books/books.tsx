import {
  ActionSheet,
  BookIcon,
  BooksIcon,
  Button,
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
import { createMemo, createSignal, For, refresh, Show } from "solid-js"
import { fileUrl, picco, run } from "../picco/picco.ts"
import type { Entry } from "../picco/schema.ts"
import { Reader } from "../reader/reader.tsx"
import { createUploads, type Upload } from "./uploads.ts"

const sizeOf = (bytes: number) =>
  bytes < 1e6 ? `${Math.max(1, Math.round(bytes / 1e3))} KB` : `${(bytes / 1e6).toFixed(1)} MB`
const formats = [".epub", ".xtc", ".xtch", ".txt", ".md"]
const isBook = (name: string) => formats.some((format) => name.toLowerCase().endsWith(format))
const canRead = (name: string) => name.toLowerCase().endsWith(".epub")
const byName = (a: Entry, b: Entry) =>
  Number(b.folder) - Number(a.folder) || a.name.localeCompare(b.name, undefined, { numeric: true })
const pageOf = (path: string) => `/books${path.split("/").map(encodeURIComponent).join("/")}`

/** A folder, or a book from it with `?read` after its address. */
export function Shelf() {
  const params = useParams()
  const location = useLocation()
  const path = () => `/${params["folder"]}`
  return (
    <Show when={location.query["read"] !== undefined} fallback={<Books />}>
      <Reader path={path()} back={pageOf(path().slice(0, path().lastIndexOf("/")))} />
    </Show>
  )
}

/** The files of one folder. The card itself is "", and a folder in it is "/Name". */
function Books() {
  const params = useParams()
  const navigate = useNavigate()
  const path = createMemo(() => (params["folder"] ? `/${params["folder"]}` : ""))
  const parent = () => pageOf(path().slice(0, path().lastIndexOf("/")))
  const entries = createMemo(async () => [...(await run(picco.files(path() || "/")))].sort(byName))
  const reload = () => refresh(entries)
  const uploads = createUploads(reload)
  const [selected, setSelected] = createSignal<Entry>()
  const [open, setOpen] = createSignal<"item" | "rename" | "delete" | "folder" | "delete folder">()
  const close = () => setOpen(undefined)
  const item = () => `${path()}/${selected()?.name}`
  const showActions = (entry: Entry) => {
    setSelected(entry)
    setOpen("item")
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
            { title: "New Folder", icon: NewFolderIcon, onSelect: () => setOpen("folder") }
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
          uploads.add([...(event.currentTarget.files ?? [])], path())
          event.currentTarget.value = ""
        }}
      />
      <Show when={uploads.uploads.length > 0}>
        <Group title="Sending">
          <For each={uploads.uploads}>
            {(upload) => (
              <UploadRow
                upload={upload}
                onStart={() => uploads.start(upload.id, upload.exists)}
                onDismiss={() => uploads.dismiss(upload.id)}
              />
            )}
          </For>
        </Group>
      </Show>

      <Show
        when={entries().length > 0}
        fallback={
          <Show
            when={path() !== ""}
            fallback={<Notice icon={<BooksIcon />} title="No Books" text="Tap + to add books to Picco." />}
          >
            <Notice icon={<FolderIcon />} title="Empty Folder" text="Tap + to add books to this folder.">
              <Button onPress={() => setOpen("delete folder")}>Delete Folder</Button>
            </Notice>
          </Show>
        }
      >
        <Group>
          <For each={entries()}>
            {(entry) =>
              entry.folder ? (
                <Row
                  href={pageOf(`${path()}/${entry.name}`)}
                  title={entry.name}
                  icon={<FileTile entry={entry} />}
                  onHold={() => showActions(entry)}
                />
              ) : (
                <Row
                  title={entry.name}
                  icon={<FileTile entry={entry} />}
                  onPress={() =>
                    canRead(entry.name) ? navigate(`${pageOf(`${path()}/${entry.name}`)}?read`) : showActions(entry)
                  }
                  onHold={() => showActions(entry)}
                >
                  <Detail text={sizeOf(entry.size)} />
                </Row>
              )
            }
          </For>
        </Group>
      </Show>

      <ActionSheet
        title={selected()?.name ?? ""}
        open={open() === "item"}
        onClose={close}
        actions={[
          ...(selected()?.folder
            ? []
            : [{ title: "Save to iPhone", icon: SaveIcon, href: fileUrl(item()), download: selected()?.name ?? "" }]),
          { title: "Rename", icon: RenameIcon, onPress: () => setOpen("rename") }
        ]}
        destructive={{ title: "Delete", icon: DeleteIcon, onPress: () => setOpen("delete") }}
      />
      <FormSheet
        title="Rename"
        fields={[{ name: "name", label: "Name", required: true, value: selected()?.name ?? "" }]}
        open={open() === "rename"}
        onClose={close}
        onSubmit={({ name }) => run(picco.move(item(), `${path()}/${name.trim()}`)).then(reload)}
      />
      <DeleteAlert
        title={`Delete “${selected()?.name}”?`}
        text={selected()?.folder ? "All books in it will be gone from Picco too." : "It will be gone from Picco."}
        open={open() === "delete"}
        onClose={close}
        onConfirm={() => run(selected()?.folder ? picco.removeFolder(item()) : picco.removeFile(item())).then(reload)}
      />
      <FormSheet
        title="New Folder"
        fields={[{ name: "name", label: "Name", required: true }]}
        open={open() === "folder"}
        onClose={close}
        onSubmit={({ name }) => run(picco.createFolder(`${path()}/${name.trim()}`)).then(reload)}
      />
      <DeleteAlert
        title="Delete this folder?"
        text="It is empty, so no books will be lost."
        open={open() === "delete folder"}
        onClose={close}
        onConfirm={() => run(picco.removeFile(path())).then(() => navigate(parent()))}
      />
    </Page>
  )
}

const FileTile = (props: { entry: Entry }) => (
  <Tile color={props.entry.folder ? "blue" : isBook(props.entry.name) ? "orange" : "gray"}>
    {props.entry.folder ? <FolderIcon /> : isBook(props.entry.name) ? <BookIcon /> : <FileIcon />}
  </Tile>
)

const UploadRow = (props: { upload: Upload; onStart: () => void; onDismiss: () => void }) => (
  <Row title={props.upload.name} error={props.upload.error}>
    <Show when={props.upload.error} fallback={<Progress label={props.upload.name} value={props.upload.progress} />}>
      <Button kind="small" onPress={() => props.onStart()}>
        {props.upload.exists ? "Replace" : "Try Again"}
      </Button>
      <Button kind="small" onPress={() => props.onDismiss()}>
        Skip
      </Button>
    </Show>
  </Row>
)
