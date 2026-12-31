# Paperside

iPhone companion firmware for BOOX Picco, built as patches on
[CrossPoint Reader](https://github.com/crosspoint-reader/crosspoint-reader).

```sh
nix develop
paperside build   # build the firmware
paperside sim     # run it in the browser
paperside check   # build it and boot it in the emulator
paperside test    # all tests, as CI runs them
```

Unofficial; not affiliated with BOOX or Apple. MIT; the built firmware is GPLv3 because CrossPoint links wolfSSL.
