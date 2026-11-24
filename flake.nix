{
  description = "stl23mf - STL to 3MF conversion and mesh repair tool";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  };

  outputs =
    { self, nixpkgs }:
    let
      supportedSystems = [
        "x86_64-linux"
        "aarch64-linux"
        "x86_64-darwin"
        "aarch64-darwin"
      ];
      forAllSystems = nixpkgs.lib.genAttrs supportedSystems;
      pkgsFor = system: nixpkgs.legacyPackages.${system};
    in
    {
      packages = forAllSystems (
        system:
        let
          pkgs = pkgsFor system;
        in
        {
          default = pkgs.rustPlatform.buildRustPackage {
            pname = "stl23mf";
            version = "0.1.0";
            src = ./.;
            cargoLock = {
              lockFile = ./Cargo.lock;
            };
            # PTY allocation (/dev/ptmx) is unavailable inside the Nix build sandbox;
            # PTY tests are verified via `devenv test`.
            checkFlags = [ "--skip=pty_" ];
            meta = with pkgs.lib; {
              description = "STL to 3MF conversion and mesh repair tool";
              license = licenses.agpl3Plus;
              mainProgram = "stl23mf";
            };
          };
          stl23mf = self.packages.${system}.default;
        }
      );

      apps = forAllSystems (system: {
        default = {
          type = "app";
          program = "${self.packages.${system}.default}/bin/stl23mf";
        };
        stl23mf = {
          type = "app";
          program = "${self.packages.${system}.default}/bin/stl23mf";
        };
      });
    };
}
