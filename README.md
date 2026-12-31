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
pnpm run companion  # use the app from the Home Screen without Picco, and share books and places with it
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

## On the iPhone

Open iPhone on the home screen of Picco and scan the code. Safari shows how to put the app on the Home Screen. From
there it also opens without Picco: the books that were opened or added on the iPhone stay on it, and the place in a book
goes to the other device the next time they meet. Neither of them needs the internet for this.

HTTPS is optional and set up on the same screen, before the app is added. Picco makes a certificate of its own, and the
iPhone has to be told to trust it. The key never leaves the reader, and the certificate is good for `paperside.local`
only.

## Releases

A tag such as `0.1.0` builds the firmware and publishes a release with it. Picco finds the next one in Settings, System,
Check for Updates. The first installation is by USB, because it also changes the layout of the flash.

MIT; the built firmware is GPLv3 because CrossPoint links wolfSSL.
