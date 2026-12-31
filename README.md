# Paperside

iPhone companion firmware for BOOX Picco, built on
[CrossPoint Reader](https://github.com/crosspoint-reader/crosspoint-reader).

```sh
nix develop
bun install
bun run app        # an emulated Picco and the iPhone app, updated as you edit it
bun run ui         # every component of the app on one page
bun run grid       # find what is wrong with the layout of the app
bun run build      # the firmware
bun run emulator   # only the emulated Picco, with the built firmware
bun run check      # test, build and boot the firmware
bun run test:all   # our tests and CrossPoint's
```

`bun run app` starts the built firmware with a card of free books from Project Gutenberg.

- http://localhost:8137 is the screen of Picco.
- http://localhost:8138 is the app as the firmware serves it. Add this one to the Home Screen of an iPhone simulator.
- http://localhost:5173 is the app from the source, with the same Picco behind it.

What is sent to the card stays there. Delete `.cache/card.img` for a new one.

| Folder | What it is |
| --- | --- |
| `src/cargo/os` | Paperside's part of the firmware: screens in Rust, a C++ bridge, patches to CrossPoint |
| `src/cargo/webserver` | The web server on the reader |
| `src/packages/apps/pwa` | The iPhone app |
| `src/packages/libs/tokens` | Spacing, sizes, radii and text styles, for the app and the reader |
| `src/packages/libs/ui` | Its components: `.style.ts` (Panda CSS), `.primitive.ts` (ui-sdk) and `.tsx` for each |
| `tools` | The commands above |
| `nix` | Every program they use |

Unofficial; not affiliated with BOOX or Apple. MIT; the built firmware is GPLv3 because CrossPoint links wolfSSL.
