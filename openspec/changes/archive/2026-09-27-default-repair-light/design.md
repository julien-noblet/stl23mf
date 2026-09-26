# Design: Enable Light Repair by Default

## Context

`stl23mf` currently defaults to `--repair none`. Most users converting STL to 3MF expect a clean, valid mesh without having to pass explicit flags.

## Goals / Non-Goals

**Goals:**
- Update `clap` CLI configuration in `src/main.rs` to set `default_value = "light"`.
- Ensure clean reporting output when default repair runs.
- Support disabling repair with `--repair none`.

**Non-Goals:**
- Changing the underlying algorithms in `src/repair/` (welding, cleanup, normals).

## Decisions

### Decision 1: Clap default value update
- **Design**:
  ```rust
  #[arg(short, long, default_value = "light", value_name = "LEVEL")]
  repair: String,
  ```
- **Rationale**: Minimal, declarative change that preserves full backwards compatibility while establishing sensible default behavior.
