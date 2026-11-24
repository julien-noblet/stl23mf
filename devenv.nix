{ pkgs, ... }:

{
  languages.rust = {
    enable = true;
    channel = "stable";
    components = [
      "rustc"
      "cargo"
      "clippy"
      "rustfmt"
      "rust-src"
      "llvm-tools-preview"
    ];
  };

  packages = [
    pkgs.rust-analyzer
    pkgs.cargo-llvm-cov
  ];

  env.RUST_SRC_PATH = "${pkgs.rustPlatform.rustLibSrc}";

  git-hooks.hooks = {
    clippy.enable = true;
    treefmt.enable = true;
  };

  enterTest = ''
    set -euo pipefail
    cargo clippy --all-targets
    cargo test
  '';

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
    coverage.exec = "cargo llvm-cov --all-targets --ignore-filename-regex 'mc_tables\\.rs' --fail-under-lines 90 --summary-only";
    coverage-html.exec = "cargo llvm-cov --all-targets --ignore-filename-regex 'mc_tables\\.rs' --html";
    stl23mf.exec = "cargo run";
  };

}
