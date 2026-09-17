{
  description = "A Nix-flake-based environment for stl23mf";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs = { self, nixpkgs }:
    let
      supportedSystems = [ "x86_64-linux" "aarch64-linux" "x86_64-darwin" "aarch64-darwin" ];
      forEachSupportedSystem = f: nixpkgs.lib.genAttrs supportedSystems (system: f {
        pkgs = import nixpkgs { inherit system; };
      });
    in
    {
      devShells = forEachSupportedSystem ({ pkgs }: {
        default = pkgs.mkShell {
          packages = with pkgs; [
            rustc
            cargo
            rustfmt
            clippy
            rust-analyzer
            uv
            (writeShellScriptBin "stl23mf" ''
              exec cargo run -- "$@"
            '')
            (writeShellScriptBin "specify" ''
              exec uvx --from specify-cli specify "$@"
            '')
            (writeShellScriptBin "specify-cli" ''
              exec specify "$@"
            '')
          ];

          shellHook = ''
            echo "Entering the stl23mf Rust development shell..."
          '';
        };
      });
    };
}
