# `pio` from the pioarduino core that CrossPoint's CI pins. The Python environment
# and the ESP32 toolchains are downloaded on first use into the git-ignored .cache.
{
  lib,
  stdenv,
  writeShellScript,
  writeShellScriptBin,
  buildFHSEnv,
  python313,
  uv,
  git,
}:
let
  setup = ''
    root="''${PAPERSIDE_ROOT:-$(${git}/bin/git rev-parse --show-toplevel)}" || exit 1
    export PLATFORMIO_CORE_DIR="''${PLATFORMIO_CORE_DIR:-$root/.cache/platformio}"
    export UV_PYTHON_DOWNLOADS=never
    mkdir -p "$root/.cache"
    pins="${./requirements-pio.txt}"
    stamp="$root/.cache/venv/.paperside-pins"
    if ! cmp -s "$pins" "$stamp"; then
      echo "Setting up PlatformIO in .cache..." >&2
      ${uv}/bin/uv venv --quiet --clear --python "$PYTHON" "$root/.cache/venv" &&
        ${uv}/bin/uv pip install --quiet --python "$root/.cache/venv/bin/python" -r "$pins" &&
        cp "$pins" "$stamp" || exit 1
    fi
    export PATH="$root/.cache/venv/bin:$PATH"
  '';
  # The toolchains are ordinary Linux binaries, so NixOS needs an FHS root for them.
  fhs = buildFHSEnv {
    name = "paperside-fhs";
    targetPkgs = p: [
      p.python313
      p.uv
      p.git
      p.stdenv.cc.cc.lib
      p.zlib
      p.ncurses
      p.libusb1
    ];
    runScript = "bash";
  };
in
if stdenv.hostPlatform.isLinux then
  let
    inner = writeShellScript "pio-inner" ''
      export PYTHON=/usr/bin/python3
      ${setup}
      exec "$root/.cache/venv/bin/pio" "$@"
    '';
  in
  writeShellScriptBin "pio" ''
    exec ${fhs}/bin/paperside-fhs ${inner} "$@"
  ''
else
  writeShellScriptBin "pio" ''
    export PYTHON=${lib.getExe python313}
    ${setup}
    exec "$root/.cache/venv/bin/pio" "$@"
  ''
