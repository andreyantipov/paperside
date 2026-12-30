# Paperside

iPhone companion firmware for BOOX Picco. Unofficial; not affiliated with BOOX or Apple.

This repository holds only Paperside's own code. The base firmware,
[CrossPoint Reader](https://github.com/crosspoint-reader/crosspoint-reader), is a pinned flake input;
Paperside is applied on top of it as an overlay.

| Path | What it is |
| --- | --- |
| `flake.nix` | Inputs, the Nix overlay, packages and the dev shell |
| `firmware/patches/` | Changes to CrossPoint files, applied in name order |
| `firmware/overlay/` | New firmware files, copied over the patched source |
| `protocol/` | The Picco ↔ iPhone protocol, shared by the parts below |
| `apps/web/` | The web page (PWA) |
| `apps/ios/` | The iPhone app, if we need one |
| `tools/` | The `paperside` command and emulator scripts |

## Commands

```sh
nix develop          # or: nix run . -- <command>
paperside build      # build the Picco firmware
paperside smoke      # boot it in QEMU and save screenshots
paperside sim        # open it in an emulator window
paperside test       # CrossPoint's host tests, on the patched source
```

Build files live in `.cache/` and `build/`, both ignored by git. The first build downloads the ESP32 toolchain.

The emulator covers the screen, touch, keys, SD card and Wi-Fi. It has no Bluetooth radio, so Bluetooth code is
tested in two ways: its logic with host tests, and the radio itself on a real Picco.

## Update CrossPoint

Change `rev` in `flake.nix`, run `nix flake lock`, then `paperside check`. A patch that no longer applies fails the build.

## License

The license of Paperside's own code is not chosen yet. The built firmware is GPLv3 as a whole, because CrossPoint links wolfSSL; see CrossPoint's
`LICENSE` and `licenses/` in the source printed by `paperside src`.
