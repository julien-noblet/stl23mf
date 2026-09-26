# Tasks: Enable Light Repair by Default

## 1. CLI Default Configuration

- [x] 1.1 Update `src/main.rs` to set default repair level to `light` in `Cli` argument definitions — verify with `cargo run -- --help` displaying `[default: light]`.

## 2. Integration Verification

- [x] 2.1 Verify default conversion on a flawed mesh executes `light` repair without explicit `--repair` flag — verify with integration test in `tests/integration_default_repair.rs`.
- [x] 2.2 Verify explicit opt-out `--repair none` preserves raw unhealed mesh — verify with integration test in `tests/integration_default_repair.rs`.
