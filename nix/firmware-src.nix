# CrossPoint + firmware/patches/*.patch (in name order) + the files of firmware/overlay.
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
  postPatch = ''
    cp -R --no-preserve=mode ${../firmware/overlay}/. .
  '';
}
