/** A page under a navigation bar with a large title, which moves into the bar as the page scrolls. */
import type { JSX } from "@solidjs/web"
import { createSignal, Errored, Loading, onSettled, Show, type ParentComponent } from "solid-js"
import { css, cva } from "../../styled-system/css"
import { roundButton } from "./glass.ts"
import { BackIcon } from "./icons.tsx"
import { messageOf } from "./work.ts"

const bar = css({
  position: "sticky",
  zIndex: "2",
  top: "0",
  display: "grid",
  gridTemplateColumns: "44px minmax(0, 1fr) 44px",
  alignItems: "center",
  gap: "12px",
  paddingTop: "calc(env(safe-area-inset-top) + 6px)",
  paddingInline: "16px",
  paddingBottom: "6px",
  // The page fades out below the bar instead of ending at a line.
  _before: {
    content: '""',
    position: "absolute",
    zIndex: "-1",
    inset: "0 0 -14px",
    background: "linear-gradient(token(colors.page) 45%, transparent)",
    pointerEvents: "none"
  }
})
const barTitle = cva({
  base: {
    gridColumn: "2",
    textStyle: "headline",
    textAlign: "center",
    overflow: "hidden",
    textOverflow: "ellipsis",
    whiteSpace: "nowrap",
    transition: "opacity 0.2s"
  },
  variants: { shown: { false: { opacity: "0" } } }
})

export const Page: ParentComponent<{ title: string; back?: string | undefined; action?: JSX.Element }> = (props) => {
  let title!: HTMLHeadingElement
  const [scrolled, setScrolled] = createSignal(false)
  onSettled(() => {
    const watch = new IntersectionObserver(([entry]) => setScrolled(!entry!.isIntersecting), {
      rootMargin: "-70px 0px 0px"
    })
    watch.observe(title)
    return () => watch.disconnect()
  })
  return (
    <main class={css({ maxWidth: "44rem", marginInline: "auto", paddingBottom: "calc(110px + env(safe-area-inset-bottom))" })}>
      <header class={bar}>
        <Show when={props.back}>
          {(back) => (
            <a class={roundButton} href={back()} aria-label="Back">
              <BackIcon />
            </a>
          )}
        </Show>
        <span class={barTitle({ shown: scrolled() })} aria-hidden="true">
          {props.title}
        </span>
        <span class={css({ gridColumn: "3" })}>{props.action}</span>
      </header>
      <h1 ref={title} class={css({ textStyle: "largeTitle", padding: "4px 20px 12px", overflowWrap: "anywhere" })}>
        {props.title}
      </h1>
      <Errored
        fallback={(error, reset) => (
          <Notice title="Picco is out of reach" text={messageOf(error())}>
            <button class={capsuleButton} onClick={reset}>
              Try Again
            </button>
          </Notice>
        )}
      >
        <Loading fallback={<Spinner />} on={props.title}>
          {props.children}
        </Loading>
      </Errored>
    </main>
  )
}

export const capsuleButton = css({
  minHeight: "50px",
  paddingInline: "24px",
  borderRadius: "full",
  textStyle: "headline",
  color: "blue",
  background: "fill",
  cursor: "pointer",
  _active: { opacity: "0.6" },
  _disabled: { opacity: "0.4" }
})

/** What a page says when it has nothing else to show. */
export const Notice: ParentComponent<{ icon?: JSX.Element; title: string; text: string }> = (props) => (
  <div
    class={css({
      display: "flex",
      flexDirection: "column",
      alignItems: "center",
      padding: "18vh 32px 32px",
      textAlign: "center",
      "& > svg": { width: "56px", height: "56px", marginBottom: "12px", strokeWidth: "1.2", color: "secondary" },
      "& > button": { marginTop: "20px" }
    })}
  >
    {props.icon}
    <p class={css({ textStyle: "title" })}>{props.title}</p>
    <p class={css({ textStyle: "subheadline", color: "secondary", marginTop: "4px" })}>{props.text}</p>
    {props.children}
  </div>
)

/** It waits a moment before it appears, so a quick answer does not flash. */
const Spinner = () => (
  <div role="status" aria-label="Loading" class={css({ display: "grid", placeItems: "center", paddingTop: "18vh", animation: "appear 0.2s 0.3s both" })}>
    <span
      class={css({
        width: "26px",
        height: "26px",
        border: "3px solid token(colors.fill)",
        borderTopColor: "gray",
        borderRadius: "full",
        animation: "turn 0.8s linear infinite"
      })}
    />
  </div>
)
