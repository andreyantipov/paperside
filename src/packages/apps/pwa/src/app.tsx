import type { JSX } from "@solidjs/web"
import { createRouter, hashHistory, useLocation, useNavigate } from "@solidjs/router"
import type { ParentComponent } from "solid-js"
import { css, cx } from "../styled-system/css"
import { Books } from "./books/books.tsx"
import { Catalogs } from "./settings/catalogs.tsx"
import { Networks } from "./settings/networks.tsx"
import { Category, ReaderSettings, Settings } from "./settings/settings.tsx"
import { useTurns } from "./turn.ts"
import { glass } from "./ui/glass.ts"
import { BooksIcon, SettingsIcon } from "./ui/icons.tsx"

/** The page is in the address after `#`, so the server has only one. */
const Router = createRouter({
  history: hashHistory(),
  routes: [
    { path: "/", component: () => useNavigate()("/books", { replace: true }) as undefined },
    { path: "/books/*folder", component: Books },
    {
      path: "/settings",
      component: ReaderSettings,
      children: [
        { path: "/", component: Settings },
        { path: "/wifi", component: Networks },
        { path: "/catalogs", component: Catalogs },
        { path: "/reader/:category", component: Category }
      ]
    }
  ]
})

export const App = () => <Router>{(props) => <Shell>{props.children}</Shell>}</Router>

const Shell: ParentComponent = (props) => {
  useTurns()
  return (
    <>
      {props.children}
      <nav
        class={cx(
          css(glass),
          css({
            position: "fixed",
            zIndex: "3",
            bottom: "calc(max(env(safe-area-inset-bottom), 21px) - 0px)",
            left: "50%",
            translate: "-50% 0",
            display: "flex",
            padding: "4px",
            borderRadius: "full",
            viewTransitionName: "tabs"
          })
        )}
      >
        <Tab path="/books" title="Books">
          <BooksIcon />
        </Tab>
        <Tab path="/settings" title="Settings">
          <SettingsIcon />
        </Tab>
      </nav>
    </>
  )
}

const Tab = (props: { path: string; title: string; children: JSX.Element }) => {
  const location = useLocation()
  const current = () => location.pathname === props.path || location.pathname.startsWith(`${props.path}/`)
  return (
    <a
      href={props.path}
      data-current={current() ? "" : undefined}
      class={css({
        display: "flex",
        flexDirection: "column",
        alignItems: "center",
        justifyContent: "center",
        gap: "1px",
        width: "104px",
        height: "54px",
        borderRadius: "full",
        textStyle: "tab",
        transition: "background 0.3s, color 0.2s",
        "& svg": { width: "27px", height: "27px" },
        "&[data-current]": { color: "blue", background: "fill" }
      })}
    >
      {props.children}
      {props.title}
    </a>
  )
}
