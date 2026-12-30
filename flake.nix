{
  description = "Paperside: iPhone companion firmware for BOOX Picco, as an overlay on CrossPoint Reader";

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
        paperside-pio = final.callPackage ./nix/pio.nix { };
        paperside-firmware-src = final.callPackage ./nix/firmware-src.nix { inherit crosspoint; };
        paperside = final.callPackage ./nix/paperside.nix { };
      };

      packages = forAllSystems (pkgs: {
        default = pkgs.paperside;
        firmware-src = pkgs.paperside-firmware-src;
        inherit (pkgs) eink-qemu;
      });

      devShells = forAllSystems (pkgs: {
        default = pkgs.mkShell {
          packages = [
            pkgs.paperside
            pkgs.paperside-pio
            pkgs.eink-qemu
            pkgs.llvmPackages_21.clang-tools
            pkgs.nodejs
          ];
        };
      });

      checks = forAllSystems (pkgs: {
        inherit (pkgs) paperside eink-qemu paperside-firmware-src;
      });

      formatter = forAllSystems (pkgs: pkgs.nixfmt);
    };
}
