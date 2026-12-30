# Prebuilt eink-qemu (CLI + Xtensa QEMU with the BOOX Picco machine).
# To update: change version and copy the digests from the release page.
{
  lib,
  stdenv,
  fetchurl,
  autoPatchelfHook,
  makeWrapper,
  darwin,
  python3,
  dosfstools,
  mtools,
  glib,
  pixman,
  libpng,
  libslirp,
  libgcrypt,
  libx11,
  SDL2,
  zlib,
}:
let
  version = "0.12.2";
  sources = {
    aarch64-darwin = {
      cli = "aarch64-apple-darwin";
      cliHash = "082bd5151ec3c954a38d8582ae87d89278d3eaf9883b1d0eaf96831888737917";
      qemu = "aarch64-apple-darwin";
      qemuHash = "2aff3872ee7045573fc872bc51c5e64f694c4900428317743221c7a5c2f69ff4";
    };
    aarch64-linux = {
      cli = "aarch64-unknown-linux-gnu";
      cliHash = "e9a02b78313b36fce08ee96eae4a7293b1c40d4618d70b65febf8f9c9c269513";
      qemu = "aarch64-linux-gnu";
      qemuHash = "0474473ecf12195647f439f980618ebb781ec9e4e876677e0786d731d76061b2";
    };
    x86_64-linux = {
      cli = "x86_64-unknown-linux-gnu";
      cliHash = "5678f288367e31833121bfa6fb770b346a9819f02c3989ba4a94c76ee6e3ca9d";
      qemu = "x86_64-linux-gnu";
      qemuHash = "7b333d7bab19c331a6b60e39f54e00f8f579154183be7f3e310cb01f43c452f6";
    };
  };
  source = sources.${stdenv.hostPlatform.system};
  release = "https://github.com/serialx/eink-qemu/releases/download/${version}";
  hostTools = lib.makeBinPath [
    python3
    dosfstools
    mtools
  ];
in
stdenv.mkDerivation {
  pname = "eink-qemu";
  inherit version;

  srcs = [
    (fetchurl {
      url = "${release}/eink-qemu-cli-${version}-${source.cli}.tar.xz";
      sha256 = source.cliHash;
    })
    (fetchurl {
      url = "${release}/eink-qemu-xtensa-softmmu-${version}-${source.qemu}.tar.xz";
      sha256 = source.qemuHash;
    })
  ];
  sourceRoot = "qemu";

  nativeBuildInputs = [
    makeWrapper
  ]
  ++ lib.optional stdenv.hostPlatform.isLinux autoPatchelfHook
  ++ lib.optional stdenv.hostPlatform.isDarwin darwin.autoSignDarwinBinariesHook;

  buildInputs = [
    glib
    pixman
    libpng
    libslirp
    libgcrypt
    libx11
    SDL2
    zlib
    stdenv.cc.cc.lib
  ];

  dontConfigure = true;
  dontBuild = true;
  # The binaries are stripped upstream; stripping again breaks their signature.
  dontStrip = true;

  installPhase = ''
    runHook preInstall
    mkdir -p $out/libexec
    cp -R . $out/libexec/qemu
    makeWrapper $out/libexec/qemu/bin/eink-qemu $out/bin/eink-qemu --prefix PATH : ${hostTools}
    makeWrapper $out/libexec/qemu/eink-qemu/run.sh $out/bin/eink-qemu-window --prefix PATH : ${hostTools}
    makeWrapper $out/libexec/qemu/eink-qemu/mkflash.py $out/bin/eink-qemu-mkflash --prefix PATH : ${hostTools}
    runHook postInstall
  '';

  # The macOS release links against Homebrew; point it at nixpkgs instead.
  preFixup = lib.optionalString stdenv.hostPlatform.isDarwin ''
    for bin in $out/libexec/qemu/bin/qemu-system-xtensa $out/libexec/qemu/plugins/*.dylib; do
      for dep in $(otool -L "$bin" | awk '$1 ~ "^/opt/homebrew/" { print $1 }'); do
        found=
        for dir in ''${NIX_LDFLAGS//-L/}; do
          if [ -e "$dir/$(basename "$dep")" ]; then found="$dir/$(basename "$dep")"; break; fi
        done
        [ -n "$found" ] || { echo "no nixpkgs library for $dep" >&2; exit 1; }
        install_name_tool -change "$dep" "$found" "$bin"
      done
    done
  '';

  meta = {
    description = "QEMU for ESP32 e-ink readers, including BOOX Picco";
    homepage = "https://github.com/serialx/eink-qemu";
    license = lib.licenses.gpl2Plus;
    platforms = builtins.attrNames sources;
    sourceProvenance = [ lib.sourceTypes.binaryNativeCode ];
    mainProgram = "eink-qemu";
  };
}
