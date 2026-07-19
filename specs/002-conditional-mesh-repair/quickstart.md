# Quickstart Validation Guide: Conditional Mesh Repair

This guide provides step-by-step commands to validate that the conditional mesh repair system works end-to-end.

---

## 1. Prerequisites

Ensure you are in the workspace root and have Rust installed:
```bash
cargo --version
```

Verify that the `002-conditional-mesh-repair` branch is active:
```bash
git branch --show-current
```

---

## 2. Validation Scenarios

### Scenario A: Clean File Skip Validation
Verify that clean models bypass the repair engine completely.

1.  **Generate a valid manifold mesh**:
    You can use the built-in test fixtures or create a valid STL file.
2.  **Run conversion**:
    ```bash
    cargo run --bin stl23mf -- specs/002-conditional-mesh-repair/fixtures/clean.stl -o ./output/
    ```
3.  **Expected Console Output**:
    ```text
    Found 1 files to process.
    Analyzing file specs/002-conditional-mesh-repair/fixtures/clean.stl
    --> 0 Naked edges
    --> 0 Planar holes
    --> 0 Non-Planar holes
    --> 0 Non-Manifold edges
    --> 0 Inverted normals
    --> 0 Duplicate faces
    --> 0 Degenerate faces
    --> 0 Disjoint shells
    No defects detected; skipping repair pipeline.
    [00:00:00] [########################################] 1/1 (0s) Batch processing complete.
    ```

---

### Scenario B: Selective Defect Repair Validation
Verify that only the detected defect types are repaired.

1.  **Prepare a broken STL**:
    Use a model with known "Planar holes" and "Naked edges".
2.  **Run conversion with verbose logging**:
    ```bash
    cargo run --bin stl23mf -- --verbose specs/002-conditional-mesh-repair/fixtures/holes.stl -o ./output/
    ```
3.  **Expected Console Output**:
    The analysis phase detects naked edges and planar holes:
    ```text
    Analyzing file specs/002-conditional-mesh-repair/fixtures/holes.stl
    --> 16 Naked edges
    --> 4 Planar holes
    ... (others 0)
    [INFO] - Executing selective repair: Planar Hole Filling
    [INFO] - Executing selective repair: Boundary Stitching
    [INFO] - Skipping repair: Inverted Normals (0 detected)
    [INFO] - Skipping repair: Duplicate Faces (0 detected)
    ```

---

### Scenario C: JSON Diagnostics Audit
Verify that diagnostics are printed correctly in JSON format for external tool integration.

1.  **Run conversion with JSON log format**:
    ```bash
    cargo run --bin stl23mf -- --log-format json specs/002-conditional-mesh-repair/fixtures/holes.stl -o ./output/
    ```
2.  **Expected Outcome**:
    The console or log stream outputs a JSON line matching the schema defined in [api.md](file:///home/julien/projects/stl23mf/specs/002-conditional-mesh-repair/contracts/api.md) with an event name `mesh_analysis` and the detailed counts under `data.defects`.
