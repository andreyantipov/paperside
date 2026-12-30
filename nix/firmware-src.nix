# CrossPoint + firmware/patches/*.patch (in name order).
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
}
