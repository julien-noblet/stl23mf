# Design: Manifold Repair Escalation and Diagnostics

## Context

See `proposal.md` for motivation. Currently, `stl23mf` runs a fixed `RepairPipeline` pass and immediately writes the 3MF output without verifying if the result is 2-manifold or notifying the user of remaining defects. Topological defects like open boundary loops or non-manifold edges prevent proper slicing in 3D printing software.

## Goals / Non-Goals

**Goals:**
- Provide a dedicated `MeshHealth` diagnostic struct reporting edge degree distributions (degree 1 open edges, degree 2 manifold edges, degree >= 3 non-manifold edges), component count, and watertight status.
- Implement an incremental repair escalation engine on the in-memory mesh (`Light` -> `Medium` -> `Max` -> `Simplify`) to heal defects without re-executing completed welding or duplicate removal passes.
- Provide a responsive interactive prompt (`[y/N]`) for single-file and batch modes, flanked by `--auto-heal` (automatic escalation) and `--non-interactive` (strict single pass without prompt).
- Integrate cumulative verbosity counting (`-v`, `-vv`, `-vvv`) to trace real-time progress, algorithmic metrics, and diagnostic dumps.
- Display a clear final topological status report before exit in all modes.

**Non-Goals:**
- Adding external mesh processing libraries (CGAL, OpenMesh, etc.); all diagnostics and repair escalation remain zero-external-dependency standard Rust.
- Modifying mesh geometry during diagnostic read-only checks.

## Decisions

### 1. `MeshHealth` Diagnostic Analysis
- **Decision**: Introduce a `MeshHealth` struct in `src/repair/mod.rs` (or `src/repair/diagnostics.rs`):
  ```rust
  pub struct MeshHealth {
      pub is_watertight: bool,
      pub open_edges: usize,
      pub non_manifold_edges: usize,
      pub manifold_edges: usize,
      pub total_edges: usize,
      pub component_count: usize,
  }
  ```
- **Rationale**: Replaces the binary `has_residual_defects` helper with actionable topological metrics that inform both user prompts and verbosity reports.
- **Alternatives considered**: Running external validator tools (e.g. via subprocess) — rejected to preserve zero external runtime dependencies and instant speed.

### 2. Incremental Escalation Pipeline
- **Decision**: Execute escalation steps directly on the active in-memory `Mesh` instead of reloading the raw input file:
  - `Escalate to Medium`: Applies `prune_orphan_islands` + `split_tangent_seams` + `compact_vertices` + `unify_normals`.
  - `Escalate to Max`: Applies advanced boundary hole capping (threshold 256 vertices) + `compact_vertices` + `unify_normals`.
  - `Escalate to Simplify`: Applies `simplify_mesh(mesh, &SimplifyOptions { preset: Some(SimplifyPreset::ExtraHigh), ... })` followed by post-simplification realignment (`apply_light_pass`).
- **Rationale**: Vertex welding and face deduplication are computationally expensive; preserving the repaired state avoids redundant operations while advancing topological healing.

### 3. Interactive vs Automated Control
- **Decision**:
  - Check `cli.auto_heal` and `cli.non_interactive`.
  - If `--auto-heal` is passed: automatically cycle through higher repair profiles until `mesh_health.is_watertight` is true or `Simplify` has run.
  - If `--non-interactive` is passed: skip prompts and do not escalate.
  - Default: if running in an interactive terminal, prompt the user with `[y/N]` before each escalation step.
  - In batch mode: reuse `StdinPrompt` to ask confirmation per non-manifold file unless `--auto-heal` or `--non-interactive` is set.

### 4. Cumulative Verbosity Levels
- **Decision**: Use `clap` with `#[arg(short, long, action = clap::ArgAction::Count)] verbose: u8`.
  - `0`: Standard milestones + final status line.
  - `1` (`-v`): Live stage progress logs + comprehensive geometric status block (bounding box, volume, edge classification).
  - `2` (`-vv`): Algorithmic metrics (hole loop lengths, component sizes, stage latency in ms).
  - `3` (`-vvv`): Deep debug details (problematic vertex coordinates, edge indices, QEM error cost).

## Risks / Trade-offs

- **[Heavily corrupted CAD imports remain non-manifold after simplify]** → Mitigation: Report the final count of residual defects explicitly and write the 3MF file so the user retains their converted model.
- **[Stdin blocking in headless / CI environments]** → Mitigation: Check `std::io::stdin().is_terminal()`; if not a terminal and neither `--auto-heal` nor `--non-interactive` is passed, default to non-interactive behavior without blocking.
- **[Batch mode prompt fatigue]** → Mitigation: `--auto-heal` and `--non-interactive` allow batch operations to run completely unattended when desired.
