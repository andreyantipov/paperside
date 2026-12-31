# CrossPoint with src/cargo/os/patches/*.patch, in name order.
{
  lib,
  applyPatches,
  crosspoint,
}:
let
  dir = ../src/cargo/os/patches;
  names = lib.filter (lib.hasSuffix ".patch") (lib.attrNames (builtins.readDir dir));
in
applyPatches {
  name = "paperside-firmware-src";
  src = crosspoint;
  patches = map (name: dir + "/${name}") names;
}
