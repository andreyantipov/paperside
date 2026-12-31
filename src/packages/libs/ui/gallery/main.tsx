/** Every component on one page: `bun run ui`. */
import { render } from "@solidjs/web"
import { createSignal } from "solid-js"
import "../ui.css"
import {
  ActionSheet, BookIcon, BooksIcon, Button, DeleteAlert, DeleteIcon, Detail, Disclosure, FormSheet, Group, Menu,
  NewFolderIcon, Page, Picker, PlusIcon, Progress, RemovableRow, RenameIcon, Row, SearchField, SegmentedControl, Select,
  SendIcon, SettingsIcon, Slider, Stepper, Switch, TabBar, TextField, Tile, WifiIcon
} from "../index.ts"

function Gallery() {
  const [open, setOpen] = createSignal<"actions" | "form" | "alert">()
  const [on, setOn] = createSignal(true)
  const [text, setText] = createSignal("")
  const [segment, setSegment] = createSignal("Books")
  const [font, setFont] = createSignal("Serif")
  const [size, setSize] = createSignal(1)
  const close = () => setOpen(undefined)
  const nothing = () => {}
  return (
    <>
      <Page
        title="Components"
        back="#"
        action={
          <Menu
            label="Add"
            icon={<PlusIcon />}
            items={[
              { title: "Send Books", icon: SendIcon, onSelect: nothing },
              { title: "New Folder", icon: NewFolderIcon, onSelect: nothing }
            ]}
          />
        }
      >
        <SearchField value={text()} onInput={setText} />
        <SegmentedControl label="Shown" options={["Books", "Notes", "Files"]} value={segment()} onChange={setSegment} />
        <Group title="Rows" note="A note below the group.">
          <Row title="A link" href="#" icon={<Tile color="blue" children={<WifiIcon />} />} />
          <Row title="With a detail" note="And a note" icon={<Tile color="orange" children={<BookIcon />} />}>
            <Detail text="734 KB" />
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
          <Row title="Stepper">
            <Stepper label="Stepper" value={5} min={0} max={10} step={1} onChange={nothing} />
          </Row>
          <Row title="Slider">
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
          <Row title="Action sheet" color="blue" onPress={() => setOpen("actions")} />
          <Row title="Form sheet" color="blue" onPress={() => setOpen("form")} />
          <Row title="Alert" color="red" onPress={() => setOpen("alert")} />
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
        title="Dune.epub"
        open={open() === "actions"}
        onClose={close}
        actions={[{ title: "Rename", icon: RenameIcon, onPress: close }]}
        destructive={{ title: "Delete", icon: DeleteIcon, onPress: close }}
      />
      <FormSheet
        title="Add Network"
        fields={[{ name: "name", label: "Name", required: true }, { name: "password", label: "Password", type: "password" }]}
        open={open() === "form"}
        onClose={close}
        onSubmit={async () => {}}
      />
      <DeleteAlert title="Delete “Dune”?" text="It will be gone from Picco." open={open() === "alert"} onClose={close} onConfirm={async () => {}} />
    </>
  )
}

render(() => <Gallery />, document.body)
