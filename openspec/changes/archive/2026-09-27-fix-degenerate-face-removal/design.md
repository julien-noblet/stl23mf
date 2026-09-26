# Design

## Context

In `src/repair/cleanup.rs`, `remove_degenerate_faces` previously checked two conditions to discard triangles:
1. Collapsed vertex indices: `t.v1 == t.v2 || t.v2 == t.v3 || t.v3 == t.v1`
2. Zero or collinear geometric area: $|(\vec{p_2} - \vec{p_1}) \times (\vec{p_3} - \vec{p_1})|^2 \le 10^{-16}$

When condition 2 deleted triangles with 3 distinct vertices, any neighbor triangles sharing edges with them lost their edge partners. In CAD tessellations (such as `precision-block.stl`), thin sliver triangles are sometimes placed along boundary edges during planar polygon triangulation. Discarding them without retriangulating the boundary creates artificial punctures in an otherwise watertight solid, yielding 11 open boundary edges in slicers.

## Goals / Non-Goals

**Goals:**
- Eliminate the creation of open boundary edges caused by deleting connected triangles.
- Reliably discard collapsed-index triangles (triangles with fewer than 3 distinct indices after vertex welding).
- Preserve surface continuity and watertightness for CAD models like `precision-block.stl`.
- Provide automated regression tests verifying that converting `precision-block.stl` results in 0 open edges.

**Non-Goals:**
- Complex Delaunay retriangulation or hole-filling passes (unnecessary because preserving connected planar slivers leaves the surface completely watertight).

## Decisions

### 1. Scope of Degenerate Face Removal
- **Choice**: Limit `remove_degenerate_faces` to triangles with collapsed vertex indices (`t.v1 == t.v2 || t.v2 == t.v3 || t.v3 == t.v1`).
- **Rationale**: A triangle with collapsed indices has fewer than 3 distinct vertices (it is topologically a line segment or a point). Removing it does not open a 2-manifold surface. In contrast, a triangle with 3 distinct vertices is an essential part of the surface connectivity graph; deleting it unconditionally removes edges and tears holes in the surface. 3D slicers and the 3MF format handle coplanar slivers without issue, whereas open edges flag the model as defective and require slicer repair.

### 2. Regression Testing with Open Edge Inspection
- **Choice**: Add an integration/regression test validating that `precision-block.stl` (or a synthetic equivalent with connected collinear triangles) retains 0 open edges after light repair.
- **Rationale**: Prevents regression in topology checks across future pipeline changes.

## Risks / Trade-offs

- **[Risk: Extremely narrow slivers remain in the mesh]**  
  → *Mitigation*: 3MF and modern slicers handle narrow coplanar triangles seamlessly, whereas open edges cause slicing artifacts and warnings. Preserving topology takes precedence over discarding geometric slivers.
