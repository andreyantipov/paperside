/** The button of this page: in Safari it shows how the app gets onto the Home Screen, elsewhere it opens the app. */
import { createSheet, InstallSheet, isInSafari } from "@paperside/ui"
import { render } from "@solidjs/web"
import "@paperside/ui/ui.css"

if (isInSafari) {
  const sheet = createSheet()
  render(
    () => <InstallSheet controller={sheet} name="Paperside" icon="/icon.png" />,
    document.body.appendChild(document.createElement("div"))
  )
  document.querySelector("#install")?.addEventListener("click", (event) => {
    event.preventDefault()
    void sheet.open()
  })
}
