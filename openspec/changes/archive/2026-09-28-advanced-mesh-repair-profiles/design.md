# Design: Advanced Multi-Tier Mesh Repair (`Medium`, `Extra`, `Ultra`)

## Context

See `proposal.md` for motivation. Currently, `stl23mf` provides repair levels `None`, `Light`, `Medium`, and `Max`. On massive composite meshes like `Jet Pack.stl` (6M+ triangles), residual defects persist:
- `cap_boundary_holes` fails on loops > 64 or 256 vertices, on concave/non-planar contours (due to fan triangulation), and on self-touching figure-8 loops.
- `split_tangent_seams` only handles degree-4 balanced seams, leaving degree-3 T-junctions and degree-5+ junctions intact.
- Adjacent shells with slightly unaligned tessellations exhibit narrow seam cracks (zip-gaps) not close enough for vertex welding.
- Complex nested/intersecting shells require volumetric reconstruction to guarantee 100% 2-manifold topology.

## Goals / Non-Goals

**Goals:**
- Upgrade `Medium` with robust ear-clipping hole triangulation and universal non-manifold edge decoupling (degree >= 3).
- Implement `Extra` profile adding adaptive boundary gap stitching (zip-gap) and open-shell relative surface area pruning.
- Implement `Ultra` profile with memory-bounded volumetric reconstruction (pre-simplification QEM -> sparse SDF voxelization -> Dual Contouring/Marching Cubes).
- Update CLI, batch mode, and auto-heal progression: `None -> Light -> Medium -> Max -> Extra -> Ultra`.

**Non-Goals:**
- Modifying STL or 3MF archive file I/O formats.
- Interactive 3D visualization or GUI.
- Unconstrained dense 3D voxel grids that exceed system RAM.

## Decisions

### 1. Ear-Clipping on Best-Fit Plane for Boundary Loops
- **Approach**: For each open boundary loop, compute covariance matrix of vertex positions, extract normal of best-fit plane, and project 3D vertices to 2D coordinates $(u, v)$. Decompose self-touching (figure-8) loops into simple non-self-intersecting cycles. Triangulate the 2D polygon using standard Ear Clipping ($O(n^2)$ with spatial indexing) and map indices back to 3D vertices.
- **Alternatives considered**:
  - *Fan triangulation*: Already used; completely fails on concave loops and creates inverted/self-intersecting triangles.
  - *Constrained Delaunay Triangulation (CDT)*: Requires external 2D CDT solver; Ear Clipping is self-contained and robust for simple polygons.

### 2. Universal Non-Manifold Edge Decoupling (Degree >= 3)
- **Approach**: For any edge shared by $k \ge 3$ triangles:
  1. Pair triangles that have the highest normal dot product (continuity).
  2. Duplicate the two vertices of the edge for each distinct pair (or remaining unpaired triangles).
  3. Reassign triangle vertex indices so that each edge in the output mesh has degree $\le 2$.
- **Alternatives considered**:
  - *Deleting non-manifold triangles*: Destructive, creates new boundary holes.
  - *Only handling degree 4*: Current behavior; leaves degree-3 T-junctions and degree-5+ junctions untouched.

### 3. Adaptive Zip-Gap Boundary Stitching (Extra Profile)
- **Approach**: Locate pairs of boundary chains within distance threshold $\delta$. Project boundary vertices from chain A onto segments of chain B and vice-versa, splitting edges at projection points to create matching vertex topologies, then weave alternating triangles across the seam.
- **Alternatives considered**:
  - *Aggressive global vertex welding with large epsilon*: Distorts fine geometric features and creates degenerate triangles.

### 4. Memory-Bounded Volumetric Reconstruction (Ultra Profile)
- **Approach**:
  1. *Pre-simplification*: If mesh exceeds 1,000,000 triangles, execute `simplify_mesh` with `SimplifyPreset::Medium` or target ratio to reduce triangle count to ~1.5M, bounding ray-intersection evaluation costs.
  2. *Sparse Block Grid / Octree*: Allocate narrow-band voxels around the mesh surface rather than a dense $1024^3$ grid (saving 90%+ RAM).
  3. *Mesh extraction*: Apply Marching Cubes or Dual Contouring to generate a mathematically guaranteed watertight 2-manifold surface.
- **Alternatives considered**:
  - *Dense grid voxelization*: A $1024^3$ dense float grid requires 4 GB for distances alone, causing out-of-memory crashes on 16 GB systems with concurrent allocations.

### 5. Profile Hierarchy & Auto-Heal Escalation Order
- `None`: Raw conversion.
- `Light`: Vertex welding, degenerate/duplicate removal, basic hole capping, outward normal unification.
- `Medium`: Light + universal degree $\ge 3$ decoupling + ear-clipping hole capping + orphan island removal.
- `Max`: Medium + extended loop capping thresholds.
- `Extra`: Max + zip-gap edge stitching + open-shell relative surface area pruning.
- `Ultra`: Extra + QEM pre-simplification + sparse SDF voxel remeshing.

## Risks / Trade-offs

- **[Risk] High CPU time on Ear Clipping of massive loops (> 5,000 vertices)**
  - *Mitigation*: Subdivide very large boundary loops into smaller monotonic sub-polygons before ear-clipping.
- **[Risk] Slight loss of sharp features during Voxel Remeshing (`Ultra`)**
  - *Mitigation*: Reserve `Ultra` as the final tier in the escalation ladder; `Medium` and `Extra` preserve exact vertex positions. Use Dual Contouring with Hermite data/QEF when available to preserve sharp corners.
- **[Risk] Memory spikes during QEM pre-simplification**
  - *Mitigation*: Process simplification in-place with existing compact vertex representations.
