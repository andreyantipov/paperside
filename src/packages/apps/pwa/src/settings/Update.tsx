import { Button, Detail, Group, Page, Progress, Row } from "@paperside/ui"
import { createSignal, Show } from "solid-js"
import { Connection } from "@pwa/companion/Connection.tsx"
import { install, problem, step } from "@pwa/companion/updating.ts"
import { checkForUpdate, installed, update } from "@pwa/picco/firmware.ts"

declare const APP_VERSION: string

/** Works without Picco too: what it had last is known. */
export function Update() {
  const [checked, setChecked] = createSignal("")
  const check = async () => {
    try {
      await checkForUpdate(true)
      setChecked(update() ? "" : "Picco has the newest version.")
    } catch {
      setChecked("The iPhone needs the internet to look for updates.")
    }
  }
  return (
    <Page title="Software Update" back="/settings" action={<Connection />}>
      <Group note={update() ? undefined : checked() || undefined}>
        <Row title="On Picco">
          <Detail text={installed() ?? "Not Known Yet"} />
        </Row>
        <Row title="On This iPhone" note="The app comes with the system of Picco.">
          <Detail text={APP_VERSION} />
        </Row>
        <Show when={!update()}>
          <Row title="Check for Updates" color="blue" onPress={() => void check()} />
        </Show>
      </Group>
      <Show when={step() ?? update()}>
        <Group note="Keep Picco near and this page open. Your books and places stay.">
          <Show
            when={step()}
            fallback={
              <Row title={`Paperside ${update()?.version}`} error={problem()}>
                <Button
                  kind="small"
                  onPress={() => {
                    const release = update()
                    if (release) void install(release)
                  }}
                >
                  {problem() ? "Try Again" : "Update"}
                </Button>
              </Row>
            }
          >
            {(now) => (
              <Row title={now().title}>
                <Show when={now().progress !== undefined}>
                  <Progress label={now().title} value={now().progress ?? 0} />
                </Show>
              </Row>
            )}
          </Show>
        </Group>
      </Show>
    </Page>
  )
}
