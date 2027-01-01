/** Whether everything is as it should be, and what to do about the rest. */
import { Detail, Group, Page, Row } from "@paperside/ui"
import { useNavigate } from "@solidjs/router"
import { createSignal, onSettled, Show } from "solid-js"
import { sync } from "@pwa/companion/companion.ts"
import { askToConnect, Connection } from "@pwa/companion/Connection.tsx"
import { booksHere } from "@pwa/companion/library.ts"
import { isOnHomeScreen } from "@pwa/install/safari.ts"
import { reader } from "@pwa/companion/settings.ts"
import { near } from "@pwa/picco/presence.ts"
import { getProfile, installInSafari, isSecure, trustedAddress } from "@pwa/picco/secure.ts"
import { Step } from "@pwa/Step.tsx"

/** What does not depend on whether Picco is near right now. */
export const isSetUp = () => isSecure() && isOnHomeScreen()

const time = new Intl.DateTimeFormat(undefined, { dateStyle: "short", timeStyle: "short" })

export function Status() {
  const navigate = useNavigate()
  const [address, setAddress] = createSignal<string>()
  onSettled(() => void (isSetUp() || trustedAddress().then(setAddress, () => {})))
  const goOn = () => {
    const trusted = address()
    if (!near()) askToConnect()
    else if (trusted && isOnHomeScreen()) installInSafari(trusted)
    else navigate("/install")
  }
  return (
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
            title={address() ? "Continue in Safari" : "Install the certificate"}
            note={near() ? undefined : "Picco has to be near."}
            onPress={goOn}
          />
          <Step number={2} title="Add it to the Home Screen" note="Safari shows how, step by step." />
          <Step number={3} title="Remove the old icon" note="Once the new one shows your books." />
        </Group>
      </Show>
      <Show when={isSetUp() && reader.status()?.direct}>
        <Group note="Install this profile once. After that there is no code to scan: your iPhone joins Picco whenever Sync is on.">
          <Row title="Join Picco Automatically" color="blue" onPress={getProfile} />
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
}
