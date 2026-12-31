# Paperside monorepo commands. Run `paperside help`.

root="$(git rev-parse --show-toplevel)"
cd "$root"
export PAPERSIDE_ROOT="$root"
work=".cache/firmware"
firmware="$work/.pio/build/picco"

usage() {
  cat <<'USAGE'
paperside <command>

  build           Build the BOOX Picco firmware
  sim             Open the built firmware in the browser emulator
  smoke           Boot the built firmware headless and check the first screens
  test            Run the host tests
  src             Print the path of the patched firmware source
  check           build, test and smoke

Flashing a real Picco is deliberately not here.
USAGE
}

need_firmware() {
  if [ ! -f "$firmware/firmware.bin" ]; then
    echo "No firmware yet. Run: paperside build" >&2
    exit 1
  fi
}

# PlatformIO writes into its project, so build in a writable copy of the store source.
prepare() {
  if [ "$(cat "$work/.src" 2>/dev/null)" != "$PAPERSIDE_SRC" ]; then
    mkdir -p "$work"
    rsync -rl --checksum --delete --chmod=u+w --exclude=/.pio --exclude=/.cache --exclude=/.src "$PAPERSIDE_SRC/" "$work/"
    echo "$PAPERSIDE_SRC" >"$work/.src"
  fi
}

# macOS can crash a process that forks after using the network, as PlatformIO does while it
# downloads. So download first, with retries, and build in a new process.
download() {
  stamp=".cache/platformio/.paperside-src"
  [ "$(cat "$stamp" 2>/dev/null)" != "$PAPERSIDE_SRC" ] || return 0
  for try in 1 2 3; do
    if pio pkg install -d "$work" -e picco; then
      echo "$PAPERSIDE_SRC" >"$stamp"
      return 0
    fi
    echo "Download failed (try $try of 3)" >&2
  done
  return 1
}

build() {
  prepare
  download
  pio run -d "$work" -e picco
}

sim() {
  need_firmware
  python3 "$PAPERSIDE_SIM" "$firmware/firmware.bin" .cache/sim "$@"
}

smoke() {
  need_firmware
  rm -rf build/smoke
  mkdir -p build
  eink-qemu run "$firmware" --machine picco --out build/smoke --script tools/sim/smoke.txt
  echo "Screens and report: build/smoke/report.html"
}

unit() {
  prepare
  # One suite links plain "expat" and expects it in a system folder.
  export CPATH="$PAPERSIDE_EXPAT_INCLUDE" LIBRARY_PATH="$PAPERSIDE_EXPAT_LIB"
  if [ -n "${PAPERSIDE_MACOS:-}" ]; then export MACOSX_DEPLOYMENT_TARGET="$PAPERSIDE_MACOS"; fi
  cmake -S "$work/test" -B build/test -G Ninja -DCMAKE_BUILD_TYPE=Release \
    -DCMAKE_C_COMPILER="$PAPERSIDE_CC" -DCMAKE_CXX_COMPILER="$PAPERSIDE_CXX" -DCMAKE_PREFIX_PATH="$PAPERSIDE_LIBS"
  cmake --build build/test
  ctest --test-dir build/test --output-on-failure -j
}

case "${1:-help}" in
  build) build ;;
  sim) shift; sim "$@" ;;
  smoke) smoke ;;
  test) unit ;;
  src) echo "$PAPERSIDE_SRC" ;;
  check) build; (unit); smoke ;;
  help | -h | --help) usage ;;
  *) usage >&2; exit 2 ;;
esac
