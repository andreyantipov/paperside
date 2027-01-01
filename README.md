# Paperside

Open firmware for the BOOX Picco e-reader with its own iPhone app: add books, read them and change settings from your
phone. The reader serves the app itself, so there is no App Store and no account. Built on
[CrossPoint Reader](https://github.com/crosspoint-reader/crosspoint-reader).

```sh
nix develop
pnpm install
pnpm run app        # an emulated Picco and the iPhone app, updated as you edit it
pnpm run ui         # every component of the app on one page
pnpm run grid       # find what is wrong with the layout of the app
pnpm run companion  # use the app without Picco, share everything with it and update it, while connections break
pnpm run build      # the firmware
pnpm run emulator   # only the emulated Picco, with the built firmware
pnpm run lint       # the rules of the project, see .linter
pnpm run fix        # format the code
pnpm run check      # test, build and boot the firmware
pnpm run test:all   # our tests and CrossPoint's
```

`pnpm run app` starts the built firmware with a card of free books from Project Gutenberg.

- http://localhost:8137 is the screen of Picco.
- http://localhost:8138 is the app as the firmware serves it. Add this one to the Home Screen of an iPhone simulator.
- http://localhost:5173 is the app from the source, with the same Picco behind it.

What is sent to the card stays there. Delete `.cache/card.img` for a new one.

| Folder                     | What it is                                                                             |
| -------------------------- | -------------------------------------------------------------------------------------- |
| `src/cargo/os`             | Paperside's part of the firmware: screens in Rust, a C++ bridge, patches to CrossPoint |
| `src/cargo/webserver`      | The web server on the reader                                                           |
| `src/packages/apps/pwa`    | The iPhone app                                                                         |
| `src/packages/libs/tokens` | Spacing, sizes, radii and text styles, for the app and the reader                      |
| `src/packages/libs/ui`     | Its components: `.style.ts` (Panda CSS), `.primitive.ts` (ui-sdk) and `.tsx` for each  |
| `tools`                    | The commands above, in TypeScript on Node                                              |
| `.linter`                  | The architecture: one rule per file, with its reason and its cases                     |
| `nix`                      | Every program they use                                                                 |

## On Picco

The first screen is the library: the book that is open, then the covers of all others, page by page. A touch opens a
book at its place. In a book the sides and a swipe turn the page, and the middle opens the controls: the library, the
contents, the size of the text, its lines and its margins. After a link they also lead back. Both screens are
Paperside's own, in Rust. CrossPoint still reads the EPUB, breaks it into pages, and has all other screens.

## On the iPhone

The first time, Picco shows two codes by itself: one joins its network, the other opens the installation in Safari. It has
three steps: install the certificate that Picco has made, trust it, and add the app to the Home Screen. HTTP is only the
way in. The app itself is added over HTTPS, because an icon keeps the address it was made with.

After that there is nothing to press. Whenever Picco is awake and the app is open, they find each other: in a Wi-Fi
network that Picco knows, or in the one that it opens itself. It keeps its own one open until the app has come through
the other, and never leaves a phone that is in it. The switch Sync on the home screen of Picco says whether they are
connected and turns all of this on and off. Turning it on shows the codes again. The app says the same at the top of
each page, and how to connect if they are not. There is one library: every EPUB is on both, and what
is added, renamed or deleted in the app is done on Picco too. The place in a book goes to the device that is behind.
After a break they go on where they were. Without Picco the app works as well: books can be read, and what is changed is
passed on when Picco is near. Nothing of this needs the internet.

The key of the certificate never leaves the reader, and it is good for `paperside.local` only.

## Releases

A tag such as `0.2.0` builds the firmware and publishes a release with it, and puts it into the branch `firmware`. The
app finds it there and shows it in Settings, Software Update. One press brings it from GitHub to the iPhone and from
there to Picco, which needs no internet itself. Picco checks it before it starts it. The first installation is by USB,
because it also changes the layout of the flash.

MIT; the built firmware is GPLv3 because CrossPoint links wolfSSL.
