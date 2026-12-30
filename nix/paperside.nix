# The one command for the whole monorepo; tools/paperside.sh is the source.
{
  writeShellApplication,
  eink-qemu,
  paperside-pio,
  paperside-firmware-src,
  git,
  rsync,
  cmake,
  ninja,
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
  ];
  runtimeEnv = {
    PAPERSIDE_SRC = paperside-firmware-src;
    PAPERSIDE_ZLIB = "${zlib.dev};${zlib}";
  };
  text = builtins.readFile ../tools/paperside.sh;
}
