# Every program that tools/main.ts runs, at the version of the flake.
{
  lib,
  stdenv,
  mkShell,
  ast-grep,
  buildFHSEnv,
  writeShellScript,
  cmake,
  eink-qemu,
  expat,
  git,
  llvmPackages_22,
  mesa,
  ninja,
  nodejs_26,
  oxfmt,
  oxlint,
  playwright-driver,
  pnpm,
  python313,
  rsync,
  rust-esp,
  uv,
  zlib,
}:
let
  # The ESP32 toolchain is made of ordinary Linux programs, which NixOS cannot run by itself.
  sandbox = buildFHSEnv {
    name = "paperside-sandbox";
    targetPkgs = p: [
      p.python313
      p.uv
      p.git
      p.stdenv.cc.cc.lib
      p.zlib
      p.ncurses
      p.libusb1
    ];
    runScript = writeShellScript "run" ''exec "$@"'';
  };
in
mkShell {
  packages = [
    ast-grep
    cmake
    eink-qemu
    git
    llvmPackages_22.clang-tools
    ninja
    nodejs_26
    oxfmt
    oxlint
    pnpm
    rsync
    rust-esp
    uv
  ];
  env = {
    # `playwright-core` in package.json has to be of the same version.
    PLAYWRIGHT_BROWSERS_PATH = playwright-driver.selectBrowsers {
      withChromium = false;
      withChromiumHeadlessShell = false;
      withFirefox = false;
      withFfmpeg = false;
    };
    # The browser brings its own libraries, but Playwright looks for them in the system.
    PLAYWRIGHT_SKIP_VALIDATE_HOST_REQUIREMENTS = "true";
    PAPERSIDE_PYTHON = if stdenv.hostPlatform.isLinux then "/usr/bin/python3" else lib.getExe python313;
    PAPERSIDE_CC = "${llvmPackages_22.clang}/bin/clang";
    PAPERSIDE_CXX = "${llvmPackages_22.clang}/bin/clang++";
    PAPERSIDE_LIBS = "${zlib.dev};${zlib};${expat.dev};${expat}";
    PAPERSIDE_EXPAT_INCLUDE = "${expat.dev}/include";
    PAPERSIDE_EXPAT_LIB = "${expat}/lib";
  }
  // lib.optionalAttrs stdenv.hostPlatform.isLinux {
    PAPERSIDE_SANDBOX = lib.getExe sandbox;
    # What the browser draws with. It has no driver of its own, and does not find the one of the system.
    __EGL_VENDOR_LIBRARY_FILENAMES = "${mesa}/share/glvnd/egl_vendor.d/50_mesa.json";
  };
  shellHook = ''
    export PATH="$PWD/node_modules/.bin:$PATH"
  '';
}
