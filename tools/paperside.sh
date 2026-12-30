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
  sim [SD_IMAGE]  Open the built firmware in an emulator window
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

build() {
  prepare
  pio run -d "$work" -e picco
}

sim() {
  need_firmware
  mkdir -p build/sim
  eink-qemu-mkflash --machine picco "$firmware" build/sim/flash-picco.bin
  X4MACHINE=picco eink-qemu-window build/sim/flash-picco.bin "${1:-build/sim/sd.img}"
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
  cmake -S "$work/test" -B build/test -G Ninja -DCMAKE_BUILD_TYPE=Release -DCMAKE_PREFIX_PATH="$PAPERSIDE_ZLIB"
  cmake --build build/test
  ctest --test-dir build/test --output-on-failure -j
}

case "${1:-help}" in
  build) build ;;
  sim) shift; sim "$@" ;;
  smoke) smoke ;;
  test) unit ;;
  src) echo "$PAPERSIDE_SRC" ;;
  check) build; unit; smoke ;;
  help | -h | --help) usage ;;
  *) usage >&2; exit 2 ;;
esac
