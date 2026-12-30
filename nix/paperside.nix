# The one command for the whole monorepo; tools/paperside.sh is the source.
{
  lib,
  stdenv,
  writeShellApplication,
  eink-qemu,
  paperside-pio,
  paperside-firmware-src,
  git,
  rsync,
  cmake,
  ninja,
  llvmPackages_22,
  python313,
  expat,
  zlib,
}:
writeShellApplication {
  name = "paperside";
  runtimeInputs = [
    eink-qemu
    paperside-pio
    git
    rsync
    cmake
    ninja
    python313
    llvmPackages_22.clang
  ];
  runtimeEnv = {
    PAPERSIDE_SRC = paperside-firmware-src;
    PAPERSIDE_SIM = ../tools/sim/serve.py;
    # Host tests use this compiler, never the one that happens to be installed.
    PAPERSIDE_CC = "${llvmPackages_22.clang}/bin/clang";
    PAPERSIDE_CXX = "${llvmPackages_22.clang}/bin/clang++";
    PAPERSIDE_LIBS = "${zlib.dev};${zlib};${expat.dev};${expat}";
    PAPERSIDE_EXPAT_INCLUDE = "${expat.dev}/include";
    PAPERSIDE_EXPAT_LIB = "${expat}/lib";
  }
  // lib.optionalAttrs stdenv.hostPlatform.isDarwin {
    # The tests need std::from_chars for floats, which macOS has since 26.
    PAPERSIDE_MACOS = "26.0";
  };
  text = builtins.readFile ../tools/paperside.sh;
}
