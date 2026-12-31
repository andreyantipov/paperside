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
import { fileUrl, picco, run } from "@pwa/picco/picco.ts"
import type { Entry } from "@pwa/picco/schema.ts"
import { Reader } from "@pwa/reader/Reader.tsx"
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
  const entries = createMemo(async () => (await run(picco.files(path() || "/"))).toSorted(byName))
  const reload = () => refresh(entries)
  const uploads = createUploads(reload)
  const actions = createSheet<Entry>()
  const renaming = createSheet<Entry>()
  const deletion = createAlert<Entry>()
  const newFolder = createSheet()
  const folderDeletion = createAlert()
  const at = (entry: Entry) => `${path()}/${entry.name}`
  const showActions = (entry: Entry) => void actions.open({ payload: entry })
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
            { title: "New Folder", icon: NewFolderIcon, onSelect: () => void newFolder.open() }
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
              <Button onPress={() => void folderDeletion.open()}>Delete Folder</Button>
            </Notice>
          </Show>
        }
      >
        <Group>
          <For each={entries()}>
            {(entry) =>
              entry.folder ? (
                <Row
                  href={pageOf(at(entry))}
                  title={entry.name}
                  icon={<FileTile entry={entry} />}
                  onHold={() => showActions(entry)}
                />
              ) : (
                <Row
                  title={entry.name}
                  icon={<FileTile entry={entry} />}
                  onPress={() => (canRead(entry.name) ? navigate(`${pageOf(at(entry))}?read`) : showActions(entry))}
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
        controller={actions}
        title={(entry) => entry.name}
        actions={(entry) => [
          ...(entry.folder
            ? []
            : [{ title: "Save to iPhone", icon: SaveIcon, href: fileUrl(at(entry)), download: entry.name }]),
          { title: "Rename", icon: RenameIcon, onPress: () => void renaming.open({ payload: entry }) }
        ]}
        destructive={(entry) => ({
          title: "Delete",
          icon: DeleteIcon,
          onPress: () => void deletion.open({ payload: entry })
        })}
      />
      <FormSheet
        controller={renaming}
        title="Rename"
        fields={(entry) => [{ name: "name", label: "Name", required: true, value: entry.name }]}
        onSubmit={({ name }, entry) => run(picco.move(at(entry), `${path()}/${name.trim()}`)).then(reload)}
      />
      <DeleteAlert
        controller={deletion}
        title={(entry) => `Delete “${entry.name}”?`}
        text={(entry) =>
          entry.folder ? "All books in it will be gone from Picco too." : "It will be gone from Picco."
        }
        onConfirm={(entry) =>
          run(entry.folder ? picco.removeFolder(at(entry)) : picco.removeFile(at(entry))).then(reload)
        }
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
