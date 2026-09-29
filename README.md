# stl23mf

Fast STL and 3MF converter, topological mesh repair utility, and mesh optimizer written in Rust.

## Features

- **Format Conversion & Assembly Support**:
  - Convert binary and ASCII STL files to valid 3MF archives.
  - Read existing 3MF files for inspection, repair, simplification, or thumbnail regeneration.
  - Full support for 3MF component assemblies (`<components>` and `<component>` tags) with 4x3 affine transformation matrices and circular reference protection.
- **Topological Mesh Repair**:
  - Vertex welding within configurable distance tolerance (`--weld-tolerance`).
  - Removal of degenerate zero-area and collapsed faces.
  - Elimination of duplicate and opposing (back-to-back zero-thickness) facets.
  - Pruning of non-manifold interior sheets and fins.
  - Decomposition and ear-clipping capping for arbitrary boundary hole loops (including concave and figure-8 loops).
  - Universal non-manifold edge decoupling (degree >= 3 T-junctions and junctions).
  - Degree-4 tangent seam splitting.
  - Disconnected orphan island removal (`--min-island-faces`).
  - Coherent normal orientation unification and outward volume alignment.
  - Adaptive boundary edge stitching and open-shell pruning (`extra`).
  - Volumetric Signed Distance Field (SDF) voxelization and remeshing (`ultra`).
- **Auto-Heal & Candidate Rollback**:
  - Objective topological penalty metric: `(non_manifold_edges * 2) + open_edges`.
  - Automatic candidate rollback across repair tiers: always retains the topologically best candidate and strictly disqualifies empty meshes.
  - `--auto-heal`: Automatically escalates repair levels (`light` → `medium` → `max` → `extra` → `simplify`) until manifold without user prompts.
- **Mesh Simplification & Planar Decimation**:
  - **QEM Edge Collapse**: Garland-Heckbert Quadric Error Metric edge collapse with strict topological protection against normal flipping and inversions.
  - Presets: `extra-high` (0.001 mm max error, default), `high` (0.01 mm), `medium` (0.1 mm), `low` (0.5 mm), `extra-low` (1.0 mm), or custom decimation percentage (`--decimate <PERCENT>`).
  - **Planar Decimation (`--simplify-planar`)**: Decimates coplanar interior facets without edge collapsing boundary contours or sharp features (`--planar-angle <DEGREES>`).
- **Isometric 3MF Thumbnails & Preview**:
  - Automatic generation of slicer-style isometric thumbnails with 3D print bed grid, soft shading, and transparency.
  - Terminal preview support (`--preview`) via Kitty, Sixel, iTerm2, or native image viewer.
- **Performance & Batch Processing**:
  - Parallel multi-threaded execution with Rayon.
  - Batch directory conversion with recursive traversal and overwrite safety.
  - Real-time progress bars (`--progress` / `--progression`) supporting single-file and multi-file batch tracking.
  - Multi-level verbosity (`-v`, `-vv`, `-vvv`).

---

## Installation

### From Source

Ensure you have Rust and Cargo installed:

```bash
git clone https://github.com/julien-noblet/stl23mf.git
cd stl23mf
cargo build --release
```

The compiled binary will be located at `target/release/stl23mf`.

---

## Usage Examples

### Basic Conversion

Convert an STL to 3MF with default `light` topological repair:

```bash
stl23mf model.stl -o model.3mf
```

If `-o` is omitted, the output defaults to the input path with a `.3mf` extension:

```bash
stl23mf model.stl # produces model.3mf
```

### Automated Repair & Auto-Heal

Automatically escalate repair tiers (`light` → `medium` → `max` → `extra` → `simplify`) if defects are detected:

```bash
stl23mf broken_model.stl --auto-heal
```

Specify a specific repair level directly:

```bash
# Medium repair: welds, prunes orphan islands, decouples T-junctions, ear-clips holes
stl23mf model.stl --repair medium

# Extra repair: adds boundary stitching and open shell pruning
stl23mf model.stl --repair extra

# Ultra repair: full volumetric SDF remeshing (manual invocation only)
stl23mf model.stl --repair ultra
```

### Mesh Simplification

Reduce polygon count using QEM decimation:

```bash
# Simplify using the default preset (extra-high: 0.001 mm max error)
stl23mf high_poly.stl -o optimized.3mf --simplify

# Simplify using a specific detail level preset
stl23mf high_poly.stl -o optimized.3mf --simplify high

# Simplify to a target reduction percentage (e.g. reduce triangle count by 50%)
stl23mf high_poly.stl -o optimized.3mf --decimate 50
```

Decimate planar coplanar facets (e.g., flat CAD faces) without altering boundaries:

```bash
stl23mf cad_part.stl -o flat_decimated.3mf --simplify-planar --planar-angle 0.5
```

### Thumbnails & Preview

Generate 3MF with embedded thumbnail and display preview in the terminal:

```bash
stl23mf model.stl --preview
```

Inspect or regenerate a thumbnail on an existing 3MF file:

```bash
stl23mf existing.3mf --regenerate-thumbnail --preview
```

### Batch Directory Processing & Progress

Process an entire directory of STL files with real-time multi-progress bars:

```bash
stl23mf ./stls/ -o ./output/ --progress --force
```

---

## Repair Levels

| Level | Description | Escalation |
| :--- | :--- | :--- |
| `none` | Raw conversion without modifying mesh topology. | No |
| `light` | **(Default)** Fast vertex welding, degenerate face removal, duplicate/opposing face removal, internal sheet pruning, small hole capping, and outward normal alignment. | Tier 1 |
| `medium` | All `light` repairs + orphan island removal (`--min-island-faces`), universal non-manifold edge decoupling (degree >= 3), and robust ear-clipping hole capping. | Tier 2 |
| `max` | All `medium` repairs + advanced topological healing preserving original geometry (no decimation). | Tier 3 |
| `extra` | All `max` repairs + adaptive boundary edge stitching across narrow gaps and open-shell pruning. | Tier 4 |
| `ultra` | Volumetric Signed Distance Field (SDF) voxelization and 2-manifold remeshing. Strictly manual; never triggered automatically by `--auto-heal`. | Explicit only |

---

## CLI Options Reference

```
Usage: stl23mf [OPTIONS] <INPUT>

Arguments:
  <INPUT>                         Input STL or 3MF file or directory path

Options:
  -o, --output <OUTPUT>           Output 3MF file or directory path
  -f, --force                     Overwrite existing output files without prompting
  -r, --repair <LEVEL>            Repair level: none, light, medium, max, extra, ultra [default: light]
      --weld-tolerance <EPSILON>  Distance tolerance for vertex welding [default: 0.0001]
      --min-island-faces <COUNT>  Face count threshold for orphan island pruning [default: 4]
      --simplify [<PRESET>]       QEM decimation preset: extra-high, high, medium, low, extra-low
      --decimate <PERCENT>        Target decimation percentage (0 to 100%)
      --simplify-planar           Decimate coplanar facets without edge collapse on boundaries
      --planar-angle <DEGREES>    Maximum normal angular deviation for coplanar decimation [default: 0.5]
      --auto-heal                 Automatically escalate repair levels if mesh is non-manifold
      --non-interactive           Disable interactive prompts and retain requested level
      --preview                   Preview 3MF thumbnail (terminal or default image viewer)
      --regenerate-thumbnail      Force thumbnail regeneration on existing 3MF files
      --no-thumbnail              Disable thumbnail generation in exported 3MF
      --progress                  Show real-time progress indicators [alias: --progression]
  -v, --verbose...                Verbosity (-v: stage progress, -vv: metrics, -vvv: debug traces)
  -h, --help                      Print help
  -V, --version                   Print version
```

---

## Attribution & Third-Party Code

This project adapts algorithms from [PrusaSlicer](https://github.com/prusa3d/PrusaSlicer) (version 3.0.0-alpha), developed by Prusa Research a.s. under the GNU AGPL-3.0 license.
Specifically:
- QEM edge collapse decimation algorithm (`QuadricEdgeCollapse.cpp`).
- Simplification detail level presets (`SimplifyGizmo.cpp`).

Based on foundational research by Michael Garland and Paul S. Heckbert (*Surface Simplification Using Quadric Error Metrics*, SIGGRAPH 1997) and Sven Forstmann (*Fast Quadric Mesh Simplification*).

See the [NOTICE](NOTICE) file for additional details.

## License

GNU Affero General Public License v3.0 (`AGPL-3.0-or-later`). See [LICENSE](LICENSE) for full terms.
