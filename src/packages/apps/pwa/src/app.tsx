import { BooksIcon, SettingsIcon, TabBar } from "@paperside/ui"
import { createRouter, hashHistory, useLocation, useNavigate } from "@solidjs/router"
import type { ParentComponent } from "solid-js"
import { Books } from "./books/books.tsx"
import { Catalogs } from "./settings/catalogs.tsx"
import { Networks } from "./settings/networks.tsx"
import { Category, ReaderSettings, Settings } from "./settings/settings.tsx"
import { useTurns } from "./turn.ts"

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
  const location = useLocation()
  return (
    <>
      {props.children}
      <TabBar
        tabs={[
          { title: "Books", href: "/books", icon: BooksIcon },
          { title: "Settings", href: "/settings", icon: SettingsIcon }
        ]}
        isCurrent={(href) => location.pathname === href || location.pathname.startsWith(`${href}/`)}
      />
    </>
  )
}
