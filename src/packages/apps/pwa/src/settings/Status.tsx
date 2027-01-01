/** Whether everything is as it should be, and what to do about the rest. */
import { Detail, Group, Page, Row } from "@paperside/ui"
import { Show } from "solid-js"
import { sync } from "@pwa/companion/companion.ts"
import { askToConnect, Connection } from "@pwa/companion/Connection.tsx"
import { booksHere } from "@pwa/companion/library.ts"
import { isOnHomeScreen } from "@pwa/install/safari.ts"
import { near } from "@pwa/picco/presence.ts"
import { installInSafari, isSecure } from "@pwa/picco/secure.ts"
import { Step } from "@pwa/Step.tsx"

/** What does not depend on whether Picco is near right now. */
export const isSetUp = () => isSecure() && isOnHomeScreen()

const goOn = () => (near() ? void installInSafari() : askToConnect())

const time = new Intl.DateTimeFormat(undefined, { dateStyle: "short", timeStyle: "short" })

export const Status = () => (
  <Page title="Status" back="/settings" action={<Connection />}>
    <Group note={isSetUp() ? "Everything is set up." : undefined}>
      <Row title="Secure Connection">
        <Detail text={isSecure() ? "On" : "Off"} />
      </Row>
      <Row title="On the Home Screen">
        <Detail text={isOnHomeScreen() ? "Yes" : "No"} />
      </Row>
    </Group>
    <Show when={!isSetUp()}>
      <Group
        title="What is left to do"
        note="An icon keeps the address it was made with, so the app is added once more. Your books come from Picco again."
      >
        <Step
          number={1}
          title="Continue in Safari"
          note={near() ? undefined : "Picco has to be near."}
          onPress={goOn}
        />
        <Step number={2} title="Add it to the Home Screen" note="Safari shows how, step by step." />
        <Step number={3} title="Remove the old icon" note="Once the new one shows your books." />
      </Group>
    </Show>
    <Group title="Sync">
      <Row title="Picco" {...(near() ? {} : { onPress: askToConnect })}>
        <Detail text={near() ? "Connected" : "Not Connected"} />
      </Row>
      <Row title="Books on This iPhone">
        <Detail text={booksHere()} />
      </Row>
      <Row title="Last Sync">
        <Detail text={sync.last() ? time.format(sync.last()) : "Never"} />
      </Row>
    </Group>
  </Page>
)
