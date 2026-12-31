# Every program that tools/main.ts runs, at the version of the flake.
{
  lib,
  stdenv,
  mkShell,
  buildFHSEnv,
  writeShellScript,
  bun,
  chromium,
  cmake,
  eink-qemu,
  expat,
  git,
  llvmPackages_22,
  ninja,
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
    bun
    cmake
    eink-qemu
    git
    llvmPackages_22.clang-tools
    ninja
    rsync
    rust-esp
    uv
  ];
  env = {
    PAPERSIDE_PYTHON = if stdenv.hostPlatform.isLinux then "/usr/bin/python3" else lib.getExe python313;
    PAPERSIDE_CC = "${llvmPackages_22.clang}/bin/clang";
    PAPERSIDE_CXX = "${llvmPackages_22.clang}/bin/clang++";
    PAPERSIDE_LIBS = "${zlib.dev};${zlib};${expat.dev};${expat}";
    PAPERSIDE_EXPAT_INCLUDE = "${expat.dev}/include";
    PAPERSIDE_EXPAT_LIB = "${expat}/lib";
  }
  // lib.optionalAttrs stdenv.hostPlatform.isLinux {
    PAPERSIDE_SANDBOX = lib.getExe sandbox;
    PAPERSIDE_CHROMIUM = lib.getExe chromium;
  };
  shellHook = ''
    export PATH="$PWD/node_modules/.bin:$PATH"
  '';
}
