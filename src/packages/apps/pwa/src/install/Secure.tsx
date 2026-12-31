import { Group, Page } from "@paperside/ui"
import { getCertificate, useSecureAddress } from "@pwa/picco/secure.ts"
import { Step } from "./Step.tsx"

/** How the iPhone comes to trust the certificate that Picco made. */
export function Secure() {
  useSecureAddress()
  return (
    <Page title="Secure Connection" back="/install">
      <Group note="Your Picco made this certificate, and the key to it never leaves the reader. It is good for paperside.local and for no other address.">
        <Step number={1} title="Download the certificate" note="Tap Allow when Safari asks." onPress={getCertificate} />
        <Step
          number={2}
          title="Install the profile"
          note="Open Settings and tap Profile Downloaded at the top, then Install."
        />
        <Step
          number={3}
          title="Trust it"
          note="In Settings, open General, About, Certificate Trust Settings, and turn Paperside on."
        />
        <Step number={4} title="Come back here" note="Paperside goes on with the secure connection by itself." />
      </Group>
    </Page>
  )
}
