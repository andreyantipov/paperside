{
  description = "Paperside: firmware for BOOX Picco with a web app for the phone, as an overlay on CrossPoint Reader";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    # The base firmware. Nothing of it is copied into this repository; bump the rev to update.
    crosspoint = {
      url = "git+https://github.com/crosspoint-reader/crosspoint-reader?ref=develop&rev=82ff6e63c72ea30de4016605bc05a916d4a2e213&submodules=1";
      flake = false;
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      crosspoint,
    }:
    let
      systems = [
        "aarch64-darwin"
        "aarch64-linux"
        "x86_64-linux"
      ];
      forAllSystems =
        f:
        nixpkgs.lib.genAttrs systems (
          system:
          f (
            import nixpkgs {
              inherit system;
              overlays = [ self.overlays.default ];
            }
          )
        );
    in
    {
      overlays.default = final: _prev: {
        eink-qemu = final.callPackage ./nix/eink-qemu.nix { };
        rust-esp = final.callPackage ./nix/rust-esp.nix { };
        paperside-firmware-src = final.callPackage ./nix/firmware-src.nix { inherit crosspoint; };
      };

      packages = forAllSystems (pkgs: {
        firmware-src = pkgs.paperside-firmware-src;
        inherit (pkgs) eink-qemu rust-esp;
      });

      devShells = forAllSystems (pkgs: {
        default = pkgs.callPackage ./nix/shell.nix { };
      });

      formatter = forAllSystems (pkgs: pkgs.nixfmt);
    };
}
