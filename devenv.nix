{ pkgs, ... }:

{
  languages.rust.enable = true;

  packages = [ pkgs.rust-analyzer ];

  env.RUST_SRC_PATH = "${pkgs.rustPlatform.rustLibSrc}";

  git-hooks.hooks = {
    clippy.enable = true;
  };

  enterTest = "cargo test";

  git-hooks.hooks = {
    treefmt.enable = true;
  };

  treefmt = {
    enable = true;

    config.programs = {
      nixfmt.enable = true;
      rustfmt.enable = true;
    };
  };

  scripts = {
    check.exec = "cargo check";
    lint.exec = "cargo clippy --all-targets";
    test.exec = "cargo test";
    stl23mf.exec = "cargo run";
  };

}
