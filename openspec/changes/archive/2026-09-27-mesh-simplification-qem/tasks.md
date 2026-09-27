# Tasks: QEM Mesh Simplification & Repair Max

## 1. Licensing and Attribution

- [x] 1.1 Update `Cargo.toml` license field to `AGPL-3.0-or-later` and create `LICENSE` file containing the GNU Affero General Public License v3.0 text; verify with `cargo check`.
- [x] 1.2 Create `NOTICE` file and update `README.md` with explicit attribution to Prusa Research a.s. (PrusaSlicer 3.0.0-alpha), Garland & Heckbert (1997), and Sven Forstmann; verify file presence and text.

## 2. QEM Mesh Simplification Engine

- [x] 2.1 Implement `SymMat` symmetric matrix (10 `f64` coefficients), determinant calculations, and triangle plane quadric generation in `src/repair/simplify.rs`; verify with unit tests.
- [x] 2.2 Implement optimal collapsed vertex solver (with Cramer's rule determinant inversion and endpoint/midpoint fallbacks for singular quadrics) in `src/repair/simplify.rs`; verify with unit tests.
- [x] 2.3 Implement topological validity guards (normal deflection threshold $\vec{n}_{new} \cdot \vec{n}_{old} \ge 0.2$ and degenerate vertex index prevention) in `src/repair/simplify.rs`; verify with unit tests.
- [x] 2.4 Implement detail level presets (`extra-high` [0.001 mm], `high` [0.01 mm], `medium` [0.1 mm], `low` [0.5 mm], `extra-low` [1.0 mm]) and decimation percentage targeting in `src/repair/simplify.rs`; verify on synthetic subdivided meshes.

## 3. Repair Max Profile & Pipeline Integration

- [x] 3.1 Extend `RepairLevel` with `Max` in `src/repair/mod.rs` and add `triangles_simplified` to `RepairReport`; verify compilation.
- [x] 3.2 Implement `RepairLevel::Max` pipeline logic: direct simplification for meshes with > 1,000,000 triangles, initial `light` pass with defect detection and fallback simplification for meshes <= 1,000,000 triangles, followed by a final light realignment pass; verify with unit tests in `src/repair/mod.rs`.

## 4. CLI Arguments & Batch Integration

- [x] 4.1 Update `src/main.rs` and `src/batch.rs` to support `--simplify [PRESET]`, `--decimate <PERCENT>`, and `--repair max`; verify CLI parsing and `--help` output with `cargo run -- --help`.
- [x] 4.2 Add CLI integration tests exercising `--simplify`, `--decimate`, and `--repair max` using procedurally generated meshes; verify with `cargo test --test cli_tests`.

## 5. Verification & Validation

- [x] 5.1 Run all unit and integration tests (`cargo test`) to ensure all tests pass and no regression occurs.
