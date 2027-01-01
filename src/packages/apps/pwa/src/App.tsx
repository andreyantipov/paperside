import { BooksIcon, SettingsIcon, TabBar } from "@paperside/ui"
import { createRouter, hashHistory, useLocation, useNavigate } from "@solidjs/router"
import { Show, type ParentComponent } from "solid-js"
import { update } from "./picco/firmware.ts"
import { COLLECTIONS, LIBRARY } from "./books/addresses.ts"
import { Shelf } from "./books/Books.tsx"
import { useCompanion } from "./companion/companion.ts"
import { ConnectSheet } from "./companion/Connection.tsx"
import { Install, Trust } from "./install/Install.tsx"
import { isInSafari } from "./install/safari.ts"
import { Catalogs } from "./settings/Catalogs.tsx"
import { Networks } from "./settings/Networks.tsx"
import { Category, Settings } from "./settings/Settings.tsx"
import { Secure } from "./settings/Secure.tsx"
import { Update } from "./settings/Update.tsx"
import { inTab, useTurns } from "./turn.ts"

/** The page is in the address after `#`, so the server has only one. */
const Router = createRouter({
  history: hashHistory(),
  routes: [
    { path: "/", component: () => useNavigate()(isInSafari() ? "/install" : "/books", { replace: true }) as undefined },
    { path: "/install", component: Install },
    { path: "/install/trust", component: Trust },
    { path: "/books/*path", component: () => <Shelf page={LIBRARY} /> },
    { path: "/collections/*path", component: () => <Shelf page={COLLECTIONS} /> },
    { path: "/settings/update", component: Update },
    { path: "/settings/secure", component: Secure },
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
      <ConnectSheet />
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
