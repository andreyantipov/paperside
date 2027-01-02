# Paperside

Open source firmware for the BOOX Picco e-reader, with a web app for your phone: add books, read them and change
settings. The phone and Picco connect directly, without an account. So far the app has only been tried on an iPhone. Built on
[CrossPoint Reader](https://github.com/crosspoint-reader/crosspoint-reader).

```sh
nix develop
pnpm install
pnpm run app        # an emulated Picco and the web app, updated as you edit it
pnpm run ui         # every component of the app on one page
pnpm run grid       # find what is wrong with the layout of the app
pnpm run optics     # measure what is drawn on the screens of Picco, after pnpm run build
pnpm run companion  # use the app without Picco, share everything with it and update it, while connections break
pnpm run build      # the firmware
pnpm run site       # paperside.app, with the app at /app
pnpm run emulator   # only the emulated Picco, with the built firmware
pnpm run lint       # the rules of the project, see .linter
pnpm run fix        # format the code
pnpm run check      # test, build and boot the firmware
pnpm run test:all   # our tests and CrossPoint's
```

`pnpm run app` starts the built firmware with a card of free books from Project Gutenberg.

- http://localhost:8137 is the screen of Picco.
- http://localhost:8137/app is the app, and knows the code that Sync on this Picco shows.

What is sent to the card stays there. Delete `.cache/card.img` for a new one.

| Folder                     | What it is                                                                            |
| -------------------------- | ------------------------------------------------------------------------------------- |
| `src/cargo/launcher`       | What Picco starts with: the desktop, the dock and the controls                        |
| `src/cargo/apps/books`     | The library and the reader                                                            |
| `src/cargo/apps/sync`      | How Picco and a phone find each other                                                 |
| `src/cargo/apps/settings`  | What can be set on Picco itself                                                       |
| `src/cargo/sdk`            | What an app that is released apart is written with                                    |
| `src/cargo/runtime`        | Runs such an app in WebAssembly, with limits                                          |
| `src/cargo/ui`             | What their screens are made of: components and a canvas, without the firmware         |
| `src/cargo/link`           | The way between a phone and the reader: WebRTC, and who may use it                    |
| `src/cargo/webserver`      | What the reader answers to the app                                                    |
| `src/cargo/os`             | Connects all this to the firmware: a C++ bridge, and patches to CrossPoint            |
| `src/packages/apps/pwa`    | The web app                                                                           |
| `src/packages/apps/site`   | The page of the project at paperside.app, which also installs the app                 |
| `src/packages/libs/tokens` | Spacing, sizes, radii and text styles, for the app and the reader                     |
| `src/packages/libs/ui`     | Its components: `.style.ts` (Panda CSS), `.primitive.ts` (ui-sdk) and `.tsx` for each |
| `tools`                    | The commands above, in TypeScript on Node                                             |
| `.linter`                  | The architecture: one rule per file, with its reason and its cases                    |
| `nix`                      | Every program they use                                                                |

## On Picco

Picco starts with its desktop: Books, Sync, Settings and the apps that were added. An app stands in any free place, or in
the dock, which has room for four. Books has
the book that is being read, and below it the library, with covers or as a dense list.

- The mark at the top left opens the menu of the system: Home, Settings, Sleep and Power Off. The name of the app beside it
  opens the menu of that app.
- A swipe up from the bottom leads to the desktop, a swipe from the left edge leads back.
- A swipe from the top, or from the middle of the desktop, brings the controls: the light, night, the remote, and how the
  page is turned: Auto, Portrait or Landscape.
- A long touch on an app, a book or a line opens its menu. On the desktop it also moves an app, or pins it to the dock.
- In a book a swipe turns the page, and so does a touch at its left or right. A touch in the middle opens the menu: the
  contents, the size, lines and margins of the text, and after a link the way back.

All of this is Paperside's own, in Rust. CrossPoint still reads the EPUB, breaks it into pages, and draws
the keyboard.

## On the phone

[paperside.app](https://paperside.app) has a button that shows how to add the app to the Home Screen. The app then reads
the code that Sync on Picco shows. Or start with the Camera: the code leads to the same steps, and the app that is added
there knows its Picco already. This takes the internet once. From then on the phone opens the app from its own copy, and gets a
newer one when there is internet.

After that there is nothing to press. Whenever Picco is awake and the app is open, they find each other: in a Wi-Fi
network that Picco knows, or in the one that it opens itself. It keeps its own one open until the app has come through
the other, and never leaves a phone that is in it. Sync in the dock of Picco says whether they are
connected, shows the codes again, and turns all of this on and off. The app says the same at the top of
each page, and how to connect if they are not. There is one library: every EPUB is on both, and what
is added, renamed or deleted in the app is done on Picco too. The place in a book goes to the device that is behind.
After a break they go on where they were. Without Picco the app works as well: books can be read, and what is changed is
passed on when Picco is near. Nothing of this needs the internet.

The app and Picco talk directly, by WebRTC, with nobody in between. The code says which Picco it is, by the fingerprint of
its certificate, and lets one phone in. Both parts come after `#` in the address, so they never leave the phone.
`src/cargo/link` describes how it works.

## Apps

Apps in the app lists what there is for Picco, from
[paperside-apps](https://github.com/andreyantipov/paperside-apps) and from every registry that you add, such as
`name/repository` on GitHub. They are released apart from the firmware. The phone gets one and brings it to Picco when it
is near, so the two do not have to be there at once.

- Notes: notes and lists, written on Picco. The phone keeps a copy to read, and brings it back to a new card.
- Calendar: a month, and what is planned for each day. Its icon shows today. Picco learns the time from the phone.

An app is one WebAssembly file. It can draw, and read and write its own folder. It has no network, and sees no books and
no settings. If it stops or takes too long, Picco closes it and goes on.

## Releases

A tag such as `0.2.0` builds the firmware and publishes a release with it. It goes into the branch `firmware`, and the app
into the branch `pages`, which is paperside.app. The app finds the firmware there and shows it in Settings, Software Update. One press brings it from GitHub to the phone and from
there to Picco, which needs no internet itself. Picco checks it before it starts it. The first installation is by USB,
because it also changes the layout of the flash.

MIT; the built firmware is GPLv3 because CrossPoint links wolfSSL.
