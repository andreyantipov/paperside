# CrossPoint + firmware/patches/*.patch (in name order) + src/, as src/paperside.
{
  lib,
  applyPatches,
  crosspoint,
}:
let
  dir = ../firmware/patches;
  names = lib.filter (lib.hasSuffix ".patch") (lib.attrNames (builtins.readDir dir));
in
applyPatches {
  name = "paperside-firmware-src";
  src = crosspoint;
  patches = map (n: dir + "/${n}") names;
  postPatch = lib.optionalString (builtins.pathExists ../src) "cp -R ${../src} src/paperside";
}
