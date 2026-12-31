import { Notice, Spinner } from "@paperside/ui"
import { Show, type ParentComponent } from "solid-js"
import { reader } from "@pwa/companion/settings.ts"
import { away } from "@pwa/picco/presence.ts"

/** What comes from Picco is here for good after the first time they met. */
export const FromPicco: ParentComponent = (props) => (
  <Show
    when={reader.known()}
    fallback={
      <Show when={away()} fallback={<Spinner />}>
        <Notice title="Waiting for Picco" text="Wake it up and keep it near. This page fills by itself." />
      </Show>
    }
  >
    {props.children}
  </Show>
)
