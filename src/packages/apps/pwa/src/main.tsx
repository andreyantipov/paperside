import { isInSafari } from "@paperside/ui"
import { render } from "@solidjs/web"
import { App } from "./App.tsx"
import { Install } from "./install/Install.tsx"
import { keepItself } from "./keep.ts"
import { hasCode } from "./picco/pairing.ts"
import "@paperside/ui/ui.css"

// Without a code somebody only looks around, and the page of the project tells what this is.
if (isInSafari && !hasCode) location.replace("/")
else if (isInSafari) render(() => <Install />, document.body)
else {
  keepItself()
  render(() => <App />, document.body)
}
