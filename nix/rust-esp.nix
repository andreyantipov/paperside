# Rust with the Xtensa backend (ESP32-S3), which upstream Rust does not have yet.
# To update: change version and copy the digests from the release page.
{
  lib,
  stdenv,
  fetchurl,
  autoPatchelfHook,
  zlib,
}:
let
  version = "1.100.0.0";
  release = "https://github.com/esp-rs/rust-build/releases/download/v${version}";
  hosts = {
    aarch64-darwin = {
      triple = "aarch64-apple-darwin";
      sha256 = "8f4f6b50d9988141e70eb709f1fe55566b885f1dd0ab90f4aff313410322c5b3";
    };
    aarch64-linux = {
      triple = "aarch64-unknown-linux-gnu";
      sha256 = "1e237827c10d1307ba7f3c58362dfdb78e31066a8d247e864136439b80497559";
    };
    x86_64-linux = {
      triple = "x86_64-unknown-linux-gnu";
      sha256 = "5a9fad3e2f842dd72719e47e38d58d76dfb8e26074c641083e02d7f66a340a0c";
    };
  };
  host = hosts.${stdenv.hostPlatform.system};
in
stdenv.mkDerivation {
  pname = "rust-esp";
  inherit version;

  srcs = [
    (fetchurl {
      url = "${release}/rust-${version}-${host.triple}.tar.xz";
      inherit (host) sha256;
    })
    (fetchurl {
      url = "${release}/rust-src-${version}.tar.xz";
      sha256 = "bec4a2e7d914c237391f9dda1f530975d92fda6fb15b3c7ccc3053cb116f9d4e";
    })
  ];
  sourceRoot = ".";

  nativeBuildInputs = lib.optional stdenv.hostPlatform.isLinux autoPatchelfHook;
  buildInputs = lib.optionals stdenv.hostPlatform.isLinux [
    stdenv.cc.cc.lib
    zlib
  ];

  dontConfigure = true;
  dontBuild = true;
  dontStrip = true;

  installPhase = ''
    runHook preInstall
    for installer in */install.sh; do
      bash "$installer" --prefix=$out --disable-ldconfig --without=rust-docs,rust-docs-json-preview
    done
    runHook postInstall
  '';

  meta = {
    description = "Rust toolchain with Xtensa support";
    homepage = "https://github.com/esp-rs/rust-build";
    license = with lib.licenses; [
      mit
      asl20
    ];
    platforms = builtins.attrNames hosts;
    sourceProvenance = [ lib.sourceTypes.binaryNativeCode ];
  };
}
