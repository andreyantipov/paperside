import { Group, Page, Row } from "@paperside/ui"
import { useNavigate } from "@solidjs/router"
import { createSignal, onSettled, Show } from "solid-js"
import { askToConnect, Connection } from "@pwa/companion/Connection.tsx"
import { near } from "@pwa/picco/presence.ts"
import { getProfile, installInSafari, isSecure, nameOfAuthority, trustedAddress } from "@pwa/picco/secure.ts"
import { isOnHomeScreen, openSettings } from "./safari.ts"
import { Step } from "@pwa/Step.tsx"

/**
 * The installation, one step on each page. HTTP is only the way in: an icon keeps the address it was made with, so the
 * certificate comes first. The step before these is on Picco, whose first code joins its network.
 */
export const Install = () => (
  <Show when={isSecure()} fallback={<Certificate />}>
    <AddToHomeScreen />
  </Show>
)

function Certificate() {
  const navigate = useNavigate()
  // Who comes back from there has installed it, and what is next is known.
  let leaves = false
  onSettled(() => {
    const goOn = () => void (leaves && !document.hidden && navigate("/install/trust"))
    document.addEventListener("visibilitychange", goOn)
    return () => document.removeEventListener("visibilitychange", goOn)
  })
  return (
    <Page title="Install Paperside" back={isOnHomeScreen() ? "/settings/status" : undefined} action={<Connection />}>
      <Group
        title="Step 1 of 3: Profile"
        note="With it, your iPhone joins Picco by itself, and nobody else can read what you send to it. Your Picco has made it, and it is good for this reader only."
      >
        <Step
          number={1}
          title="Download the profile"
          note="Tap Allow when the iPhone asks."
          onPress={() => (near() ? getProfile() : askToConnect())}
        />
        <Step
          number={2}
          title="Open Settings"
          note="Tap Profile Downloaded at the top, then Install."
          onPress={() => {
            leaves = true
            openSettings()
          }}
        />
        <Step number={3} title="Come back here" />
      </Group>
      <Group>
        <Row title="Continue" color="blue" onPress={() => navigate("/install/trust")} />
      </Group>
    </Page>
  )
}

/** The iPhone asks for this apart from the profile. The app goes on by itself when somebody comes back from there. */
export function Trust() {
  const [authority, setAuthority] = createSignal("Paperside")
  const [busy, setBusy] = createSignal(false)
  const [refused, setRefused] = createSignal(false)
  const look = async () => {
    setAuthority((await nameOfAuthority()) ?? "Paperside")
    const address = await trustedAddress()
    // An icon keeps the address it was made with, so this app stays what it is, and Safari adds another.
    if (address && !isOnHomeScreen()) location.replace(`${address}/`)
    return address
  }
  const goOn = async () => {
    setBusy(true)
    await look().then(
      (address) => {
        setRefused(address === undefined)
        if (address && isOnHomeScreen()) installInSafari(address)
      },
      () => askToConnect()
    )
    setBusy(false)
  }
  onSettled(() => {
    const lookAgain = () => void (!document.hidden && look().catch(() => {}))
    document.addEventListener("visibilitychange", lookAgain)
    lookAgain()
    return () => document.removeEventListener("visibilitychange", lookAgain)
  })
  return (
    <Page title="Install Paperside" back="/install" action={<Connection />}>
      <Group
        title="Step 2 of 3: Trust"
        note={
          isOnHomeScreen() ? "Then tap Continue, and Safari opens." : "Then Paperside goes on with HTTPS by itself."
        }
      >
        <Step
          number={1}
          title="Open Settings"
          note="Tap General, About, and Certificate Trust Settings at the very bottom."
          onPress={openSettings}
        />
        <Step
          number={2}
          title={`Turn on ${authority()}`}
          note="If it is not there, go back and install the profile. Remove one with another number."
        />
        <Step number={3} title="Come back here" />
      </Group>
      <Group>
        <Row
          title={busy() ? "Checking…" : "Continue"}
          color="blue"
          onPress={() => void (busy() || goOn())}
          error={refused() ? `${authority()} is not turned on yet.` : undefined}
        />
      </Group>
    </Page>
  )
}

/** On the Home Screen the app keeps its files and opens without Picco. */
const AddToHomeScreen = () => (
  <Page title="Install Paperside" action={<Connection />}>
    <Group
      title="Step 3 of 3: Home Screen"
      note="From there, Paperside also opens without Picco, with all your books. Remove an older icon."
    >
      <Step number={1} title="Open the Share menu" note="Tap ••• next to the address, then Share." />
      <Step number={2} title="Choose Add to Home Screen" note="It may be under View More." />
      <Step number={3} title="Tap Add" note="Leave Open as Web App on." />
      <Step number={4} title="Open Paperside from the Home Screen" />
    </Group>
    <Group>
      <Row title="Continue in Safari" color="blue" href="/books" />
    </Group>
  </Page>
)
