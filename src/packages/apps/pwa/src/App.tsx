import { BooksIcon, SettingsIcon, TabBar } from "@paperside/ui"
import { createRouter, hashHistory, useLocation, useNavigate } from "@solidjs/router"
import { Show, type ParentComponent } from "solid-js"
import { update } from "./picco/firmware.ts"
import { COLLECTIONS, LIBRARY } from "./books/addresses.ts"
import { Shelf } from "./books/Books.tsx"
import { useCompanion } from "./companion/companion.ts"
import { Install, isInSafari } from "./install/Install.tsx"
import { Secure } from "./install/Secure.tsx"
import { Catalogs } from "./settings/Catalogs.tsx"
import { Networks } from "./settings/Networks.tsx"
import { Category, Settings } from "./settings/Settings.tsx"
import { Update } from "./settings/Update.tsx"
import { inTab, useTurns } from "./turn.ts"

/** The page is in the address after `#`, so the server has only one. */
const Router = createRouter({
  history: hashHistory(),
  routes: [
    { path: "/", component: () => useNavigate()(isInSafari() ? "/install" : "/books", { replace: true }) as undefined },
    { path: "/install", component: Install },
    { path: "/install/secure", component: Secure },
    { path: "/books/*path", component: () => <Shelf page={LIBRARY} /> },
    { path: "/collections/*path", component: () => <Shelf page={COLLECTIONS} /> },
    { path: "/settings/update", component: Update },
    { path: "/settings", component: Settings },
    { path: "/settings/wifi", component: Networks },
    { path: "/settings/catalogs", component: Catalogs },
    { path: "/settings/reader/:category", component: Category }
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
      <Show when={!location.pathname.startsWith("/install")}>
        <TabBar
          tabs={[
            { title: "Library", href: LIBRARY, icon: BooksIcon },
            { title: "Settings", href: "/settings", icon: SettingsIcon, isNew: update() !== undefined }
          ]}
          covered={location.query["read"] !== undefined}
          isCurrent={(href) => `${inTab(location.pathname)}/`.startsWith(`${href}/`)}
        />
      </Show>
    </>
  )
}
