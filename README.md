# stl23mf

Fast STL to 3MF converter and mesh repair utility written in pure Rust.

## Features

- **Format Conversion**: Convert binary and ASCII STL files to valid 3MF archives.
- **Topological Mesh Repair**:
  - Vertex welding within configurable distance tolerance (`weld-tolerance`).
  - Removal of degenerate zero-area / collapsed faces.
  - Elimination of duplicate and opposing (back-to-back) facets.
  - Pruning of non-manifold interior sheets/fins.
  - Boundary hole loop capping.
  - Coherent normal orientation unification and outward volume alignment.
- **QEM Mesh Simplification (PrusaSlicer-inspired)**:
  - Garland-Heckbert Quadric Error Metric edge collapse decimation.
  - Detail level presets: `extra-high` (0.001 mm max error, default), `high` (0.01 mm), `medium` (0.1 mm), `low` (0.5 mm), `extra-low` (1.0 mm).
  - Target decimation percentage (`--decimate <PERCENT>`).
  - Strict topological protection against normal flipping and self-inversion.
- **Repair Levels**:
  - `none`: Raw conversion without mesh modifications.
  - `light` (default): Fast manifold repair and normal unification.
  - `max`: Automated repair with automatic fallback to QEM simplification if residual defects remain, direct simplification for meshes with > 1,000,000 triangles, and a final light realignment pass.
- **Batch Processing**: Recursive directory conversion with overwrite protection and summary reporting.

## Usage

```bash
# Basic conversion with default light repair
stl23mf model.stl -o model.3mf

# Conversion with max repair
stl23mf model.stl -o model.3mf --repair max

# Mesh simplification with default preset (extra-high: 0.001 mm)
stl23mf model.stl -o model.3mf --simplify

# Mesh simplification with specific preset
stl23mf model.stl -o model.3mf --simplify high

# Mesh simplification with target decimation ratio
stl23mf model.stl -o model.3mf --decimate 50

# Directory batch processing
stl23mf ./stl_folder -o ./output_folder --force
```

## Attribution & Third-Party Code

This project adapts algorithms from [PrusaSlicer](https://github.com/prusa3d/PrusaSlicer) (version 3.0.0-alpha), developed by Prusa Research a.s. under the GNU AGPL-3.0 license.
Specifically:
- QEM edge collapse decimation algorithm (`QuadricEdgeCollapse.cpp`).
- Simplification detail level presets (`SimplifyGizmo.cpp`).

Based on foundational research by Michael Garland and Paul S. Heckbert (*Surface Simplification Using Quadric Error Metrics*, SIGGRAPH 1997) and Sven Forstmann (*Fast Quadric Mesh Simplification*).

See the [NOTICE](NOTICE) file for additional details.

## License

GNU Affero General Public License v3.0 (`AGPL-3.0-or-later`). See [LICENSE](LICENSE) for full terms.
