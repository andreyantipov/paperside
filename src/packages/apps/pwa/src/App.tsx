import { BooksIcon, SettingsIcon, TabBar } from "@paperside/ui"
import { createRouter, hashHistory, useLocation, useNavigate } from "@solidjs/router"
import { Show, type ParentComponent } from "solid-js"
import { Shelf } from "./books/Books.tsx"
import { useCompanion } from "./companion/companion.ts"
import { Catalogs } from "./settings/Catalogs.tsx"
import { Networks } from "./settings/Networks.tsx"
import { Category, ReaderSettings, Settings } from "./settings/Settings.tsx"
import { useTurns } from "./turn.ts"

/** The page is in the address after `#`, so the server has only one. */
const Router = createRouter({
  history: hashHistory(),
  routes: [
    { path: "/", component: () => useNavigate()("/books", { replace: true }) as undefined },
    { path: "/books/*folder", component: Shelf },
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
  useCompanion()
  const location = useLocation()
  return (
    <>
      {props.children}
      <Show when={location.query["read"] === undefined}>
        <TabBar
          tabs={[
            { title: "Books", href: "/books", icon: BooksIcon },
            { title: "Settings", href: "/settings", icon: SettingsIcon }
          ]}
          isCurrent={(href) => location.pathname === href || location.pathname.startsWith(`${href}/`)}
        />
      </Show>
    </>
  )
}
