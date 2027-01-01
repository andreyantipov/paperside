import { AppsIcon, BooksIcon, SettingsIcon, TabBar } from "@paperside/ui"
import { createRouter, hashHistory, useLocation, useNavigate } from "@solidjs/router"
import { Show, type ParentComponent } from "solid-js"
import { update } from "./picco/firmware.ts"
import { COLLECTIONS, LIBRARY } from "./books/addresses.ts"
import { Shelf } from "./books/Books.tsx"
import { AppPage } from "./apps/AppPage.tsx"
import { Apps } from "./apps/Apps.tsx"
import { BooksPage } from "./apps/BooksPage.tsx"
import { Registries } from "./apps/Registries.tsx"
import { TextPage } from "./apps/TextPage.tsx"
import { apps } from "./companion/apps.ts"
import { useCompanion } from "./companion/companion.ts"
import { ConnectSheet } from "./companion/Connection.tsx"
import { Install, Trust } from "./install/Install.tsx"
import { isInSafari } from "./install/safari.ts"
import { Catalogs } from "./settings/Catalogs.tsx"
import { Networks } from "./settings/Networks.tsx"
import { Category, Settings } from "./settings/Settings.tsx"
import { Status } from "./settings/Status.tsx"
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
    { path: "/settings/status", component: Status },
    { path: "/settings", component: Settings },
    { path: "/settings/wifi", component: Networks },
    { path: "/settings/reader/:category", component: () => <Category back="/settings" /> },
    { path: "/apps", component: Apps },
    { path: "/apps/books", component: BooksPage },
    { path: "/apps/books/catalogs", component: Catalogs },
    { path: "/apps/books/:category", component: () => <Category back="/apps/books" /> },
    { path: "/apps/registries", component: Registries },
    { path: "/apps/:app", component: AppPage },
    { path: "/apps/:app/:name", component: TextPage }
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
            { title: "Books", href: LIBRARY, icon: BooksIcon },
            { title: "Apps", href: "/apps", icon: AppsIcon, isNew: apps.hasUpdates() },
            { title: "Settings", href: "/settings", icon: SettingsIcon, isNew: update() !== undefined }
          ]}
          covered={location.query["read"] !== undefined}
          isCurrent={(href) => `${inTab(location.pathname)}/`.startsWith(`${href}/`)}
        />
      </Show>
    </>
  )
}
