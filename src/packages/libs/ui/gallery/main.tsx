/** Every component on one page: `pnpm run ui`. */
import { render } from "@solidjs/web"
import { createSignal } from "solid-js"
import "@paperside/ui/ui.css"
import {
  ActionSheet,
  BookIcon,
  BooksIcon,
  Button,
  Cover,
  Covers,
  createAlert,
  createSheet,
  DeleteAlert,
  DeleteIcon,
  Detail,
  Disclosure,
  FormSheet,
  GridIcon,
  DotsIcon,
  FolderIcon,
  RowsIcon,
  Group,
  Menu,
  Page,
  Picker,
  Progress,
  PromptSheet,
  RemovableRow,
  RenameIcon,
  Row,
  SearchField,
  SegmentedControl,
  Select,
  SettingsIcon,
  Slider,
  Jacket,
  Switch,
  SyncIcon,
  TabBar,
  TextField,
  Tile,
  WifiIcon
} from "@paperside/ui"

function Gallery() {
  const actions = createSheet()
  const form = createSheet()
  const prompt = createSheet()
  const alert = createAlert()
  const [on, setOn] = createSignal(true)
  const [text, setText] = createSignal("")
  const [segment, setSegment] = createSignal("Books")
  const [font, setFont] = createSignal("Serif")
  const [size, setSize] = createSignal(1)
  const nothing = () => {}
  return (
    <>
      <Page
        title="Components"
        back="#"
        action={
          <>
            <Menu
              label="View Options"
              icon={<DotsIcon />}
              choices={{
                all: [
                  { value: "covers", title: "Covers", icon: GridIcon },
                  { value: "rows", title: "List", icon: RowsIcon }
                ],
                value: "covers",
                onChange: nothing
              }}
              items={[{ title: "Collections", icon: FolderIcon, onSelect: nothing }]}
            />
            <Button kind="round" label="Sync" busy on>
              <SyncIcon />
            </Button>
          </>
        }
      >
        <SearchField value={text()} onInput={setText} />
        <SegmentedControl label="Shown" options={["Books", "Notes", "Files"]} value={segment()} onChange={setSegment} />
        <Covers>
          <Cover
            title="Dune"
            author="Frank Herbert"
            note="42%"
            remote
            arrived={0.4}
            onPress={nothing}
            onMore={nothing}
          />
          <Cover
            title="The Life and Strange Surprizing Adventures of Robinson Crusoe"
            onPress={nothing}
            onMore={nothing}
          />
        </Covers>
        <Group title="Rows" note="A note below the group.">
          <Row title="A link" href="#" icon={<Tile color="blue" children={<WifiIcon />} />} />
          <Row title="With a detail" note="And a note" icon={<Tile color="orange" children={<BookIcon />} />}>
            <Detail text="734 KB" />
          </Row>
          <Row title="Installed">
            <Detail text="A detail that is much too long for the row" />
          </Row>
          <RemovableRow title="Swipe me to the left" onRemove={async () => {}} />
          <Disclosure title="More rows">
            <Row title="Inside" />
          </Disclosure>
        </Group>
        <Group title="Input">
          <Row label title="Switch">
            <Switch on={on()} onChange={setOn} />
          </Row>
          <Row title="Slider" wide>
            <Slider label="Slider" value={40} min={0} max={100} onChange={nothing} />
          </Row>
          <Row label title="Select">
            <Select options={["Small", "Medium", "Large"]} value={size()} onChange={setSize} />
          </Row>
          <Row label title="Text">
            <TextField value="" placeholder="Not Set" />
          </Row>
        </Group>
        <Picker title="Picker" options={["Serif", "Sans", "Mono"]} value={font()} onChange={setFont} />
        <Group title="Presentation">
          <Row title="Action sheet" color="blue" onPress={() => void actions.open()} />
          <Row title="Prompt" color="blue" onPress={() => void prompt.open()} />
          <Row title="Form sheet" color="blue" onPress={() => void form.open()} />
          <Row title="Alert" color="red" onPress={() => void alert.open()} />
        </Group>
        <Group title="Status and buttons">
          <Row title="Progress">
            <Progress label="Progress" value={0.6} />
          </Row>
          <Row title="Failed" error="What went wrong">
            <Button kind="small">Try Again</Button>
          </Row>
          <Row title="Large">
            <Button>Button</Button>
          </Row>
          <RemovableRow
            title="Dune"
            note="Frank Herbert"
            icon={<Jacket small title="Dune" />}
            onPress={nothing}
            onRemove={nothing}
          />
        </Group>
      </Page>
      <TabBar
        tabs={[
          { title: "Books", href: "#books", icon: BooksIcon },
          { title: "Settings", href: "#settings", icon: SettingsIcon }
        ]}
        isCurrent={(href) => href === "#books"}
      />
      <ActionSheet
        controller={actions}
        title={() => "Dune.epub"}
        actions={() => [{ title: "Rename", icon: RenameIcon, onPress: nothing }]}
        destructive={() => ({ title: "Delete", icon: DeleteIcon, onPress: nothing })}
      />
      <PromptSheet
        controller={prompt}
        state="working"
        title="Connect to Picco"
        text="Open Sync on Picco and keep it near. Your iPhone joins it by itself."
        action={{ title: "Try Now", onPress: nothing }}
        other={{ title: "Scan the Code", onPress: nothing }}
      />
      <FormSheet
        controller={form}
        title="Add Network"
        fields={() => [
          { name: "name", label: "Name", required: true },
          { name: "password", label: "Password", type: "password" }
        ]}
        onSubmit={async () => {}}
      />
      <DeleteAlert
        controller={alert}
        title={() => "Delete “Dune”?"}
        text={() => "It will be gone from Picco."}
        onConfirm={async () => {}}
      />
    </>
  )
}

render(() => <Gallery />, document.body)
