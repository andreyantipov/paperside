import { render } from "@solidjs/web"
import { App } from "./App.tsx"
import { keepItself } from "./keep.ts"
import { isInSafari } from "./safari.ts"
import "@paperside/ui/ui.css"

// The page of the project shows how it is added, and needs the code of Picco for that.
if (isInSafari) location.replace(`/${location.hash}`)
else {
  keepItself()
  render(() => <App />, document.body)
}
