# Paperside

iPhone companion firmware for BOOX Picco, built on
[CrossPoint Reader](https://github.com/crosspoint-reader/crosspoint-reader).

```sh
nix develop
bun install
bun run app        # the iPhone app on this computer, updated as you edit it
bun run ui         # every component of the app on one page
bun run build      # the firmware
bun run emulator   # the built firmware in the browser
bun run check      # test, build and boot the firmware
bun run test:all   # our tests and CrossPoint's
```

| Folder | What it is |
| --- | --- |
| `src/cargo/os` | Paperside's part of the firmware: screens in Rust, a C++ bridge, patches to CrossPoint |
| `src/cargo/webserver` | The web server on the reader |
| `src/packages/apps/pwa` | The iPhone app |
| `src/packages/libs/ui` | Its components: `.style.ts` (Panda CSS), `.primitive.ts` (ui-sdk) and `.tsx` for each |
| `tools` | The commands above |
| `nix` | Every program they use |

Unofficial; not affiliated with BOOX or Apple. MIT; the built firmware is GPLv3 because CrossPoint links wolfSSL.
