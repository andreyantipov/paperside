import { Button, createSheet, InstallSheet, Notice, Page } from "@paperside/ui"
import { onSettled } from "solid-js"

const sheet = createSheet()

/**
 * What the code on Picco leads to. Safari gives the icon the address of this page, with the code in it, so the app knows
 * its Picco from the first moment on.
 */
export const Install = () => {
  onSettled(() => void sheet.open())
  return (
    <Page title="Paperside">
      <Notice title="Companion App" text="Once it is on the Home Screen, it knows your Picco.">
        <Button onPress={() => void sheet.open()}>Install</Button>
      </Notice>
      <InstallSheet controller={sheet} name="Paperside" icon={`${import.meta.env.BASE_URL}icon.png`} />
    </Page>
  )
}
