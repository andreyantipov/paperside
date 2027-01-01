import {
  ControlsIcon,
  Detail,
  DisplayIcon,
  Group,
  LockIcon,
  Page,
  Row,
  RowsIcon,
  Select,
  SettingsIcon,
  Slider,
  Switch as Toggle,
  SyncIcon,
  TextField,
  TextIcon,
  Tile,
  WifiIcon
} from "@paperside/ui"
import { useParams } from "@solidjs/router"
import { For, Match, onSettled, Show, Switch } from "solid-js"
import { reader } from "@pwa/companion/settings.ts"
import { askToConnect, Connection } from "@pwa/companion/Connection.tsx"
import { update } from "@pwa/picco/firmware.ts"
import { away, near } from "@pwa/picco/presence.ts"
import type { Setting } from "@pwa/picco/schema.ts"
import { FromPicco } from "./FromPicco.tsx"
import { isSetUp } from "./Status.tsx"

const AGAIN = 5000

/** The names that CrossPoint gives to what has to do with reading. They stand with the app Books. */
const READING = new Set(["Reader", "Customise Status Bar"])
const categories = () => [...new Set(reader.settings().map((setting) => setting.category))]
export const ofBooks = () => categories().filter((category) => READING.has(category))
const ofPicco = () => categories().filter((category) => !READING.has(category))

/** Shows what the iPhone knows, so it opens at once, with or without Picco. */
export function Settings() {
  return (
    <Page title="Settings" action={<Connection />}>
      <Group>
        <Row href="/settings/update" title="Software Update" icon={<Tile color="gray" children={<SyncIcon />} />}>
          <Show when={update()}>{(release) => <Detail text={release().version} />}</Show>
        </Row>
        <Row href="/settings/status" title="Status" icon={<Tile color="green" children={<LockIcon />} />}>
          <Detail text={isSetUp() ? "Ready" : "Not Finished"} />
        </Row>
      </Group>
      <FromPicco>
        <Group>
          <Row
            title="BOOX Picco"
            note={near() ? reader.status()?.network : undefined}
            {...(near() ? {} : { onPress: askToConnect })}
          >
            <Detail text={near() ? `${reader.status()?.battery}%` : "Not Connected"} />
          </Row>
        </Group>
        <Group>
          <Row href="/settings/wifi" title="Wi-Fi" icon={<Tile color="blue" children={<WifiIcon />} />} />
        </Group>
        <Group>
          <For each={ofPicco()}>
            {(category) => (
              <Row
                href={`/settings/reader/${encodeURIComponent(category)}`}
                title={category}
                icon={<CategoryTile name={category} />}
              />
            )}
          </For>
        </Group>
      </FromPicco>
    </Page>
  )
}

export const CategoryTile = (props: { name: string }) => (
  <Switch fallback={<Tile color="gray" children={<SettingsIcon />} />}>
    <Match when={props.name === "Display"}>
      <Tile color="blue" children={<DisplayIcon />} />
    </Match>
    <Match when={props.name === "Reader"}>
      <Tile color="indigo" children={<TextIcon />} />
    </Match>
    <Match when={props.name === "Customise Status Bar"}>
      <Tile color="gray" children={<RowsIcon />} />
    </Match>
    <Match when={props.name === "Controls"}>
      <Tile color="green" children={<ControlsIcon />} />
    </Match>
  </Switch>
)

/** One category of the reader's own settings. */
export function Category(props: { back: string }) {
  const params = useParams()
  const category = () => params["category"] ?? ""
  // They can be changed on Picco too, where its switch is.
  onSettled(() => {
    const read = () => void (away() || document.hidden || reader.exchange().catch(() => {}))
    read()
    const timer = setInterval(read, AGAIN)
    return () => clearInterval(timer)
  })
  return (
    <Page title={category()} back={props.back} action={<Connection />}>
      <FromPicco>
        <Group>
          <For each={reader.settings().filter((setting) => setting.category === category())} keyed={(item) => item.key}>
            {(setting) => (
              // A label would hand every touch in it to the slider.
              <Row
                title={setting().name}
                note={setting().locked ? "Set by the side switch" : undefined}
                label={setting().type !== "value"}
                wide={setting().type === "value"}
                error={reader.refused(setting().key)}
              >
                <Control setting={setting()} onSave={(value) => void reader.set(setting().key, value)} />
              </Row>
            )}
          </For>
        </Group>
      </FromPicco>
    </Page>
  )
}

function Control(props: { setting: Setting; onSave: (value: number | string) => void }) {
  const as = <T extends Setting["type"]>(type: T) => {
    const setting = props.setting
    return setting.type === type ? (setting as Extract<Setting, { type: T }>) : undefined
  }
  return (
    <Switch>
      <Match when={as("toggle")}>
        {(setting) => (
          <Toggle
            on={setting().value !== 0}
            disabled={setting().locked ?? false}
            onChange={(on) => props.onSave(on ? 1 : 0)}
          />
        )}
      </Match>
      <Match when={as("enum")}>
        {(setting) => (
          <Select options={setting().options} value={setting().value} onChange={(value) => props.onSave(value)} />
        )}
      </Match>
      <Match when={as("value")}>
        {(setting) => (
          <Slider
            label={props.setting.name}
            value={setting().value}
            min={setting().min}
            max={setting().max}
            step={setting().step}
            onChange={(value) => props.onSave(value)}
          />
        )}
      </Match>
      <Match when={as("text")}>
        {(setting) => (
          <TextField placeholder="Not Set" value={setting().value} onChange={(value) => props.onSave(value)} />
        )}
      </Match>
    </Switch>
  )
}
