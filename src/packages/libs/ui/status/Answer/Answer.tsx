import { Errored, Loading, type ParentComponent } from "solid-js"
import { Button } from "@ui/actions/Button/Button.tsx"
import { Notice } from "@ui/layout/Notice/Notice.tsx"
import { messageOf } from "@ui/status/Problem/Problem.tsx"
import { Spinner } from "@ui/status/Spinner/Spinner.tsx"

/** The part of a page that has to be asked for: it waits for the answer, and says why there is none. */
export const Answer: ParentComponent<{
  /** Something else is asked for when this changes. */
  on?: unknown
}> = (props) => (
  <Errored
    fallback={(error, reset) => (
      <Notice title="Picco does not answer" text={messageOf(error())}>
        <Button onPress={reset}>Try Again</Button>
      </Notice>
    )}
  >
    <Loading fallback={<Spinner />} on={props.on}>
      {props.children}
    </Loading>
  </Errored>
)
