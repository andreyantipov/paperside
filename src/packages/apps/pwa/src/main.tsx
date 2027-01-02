import { render } from "@solidjs/web"
import { App } from "./App.tsx"
import { keepItself } from "./keep.ts"
import "@paperside/ui/ui.css"

/** Safari on an iPhone cannot keep the app, so there the page shows how to add it to the Home Screen. */
const isInSafari =
  navigator.userAgent.includes("iPhone") && (navigator as { standalone?: boolean }).standalone === false
if (isInSafari) location.replace("/")
else {
  keepItself()
  render(() => <App />, document.body)
}
