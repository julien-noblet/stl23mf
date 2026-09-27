# mesh-repair Specification

## Purpose

Provides algorithms to repair mesh topology, heal non-manifold defects, weld coincident vertices, and enforce consistent normal orientations.

## Requirements

### Requirement: Vertex Welding
The system SHALL identify vertices that are within a specified distance tolerance (epsilon) and merge them into a single canonical vertex, updating all triangle face indices accordingly and removing unreferenced vertices.

#### Scenario: Duplicate coincident vertices merged
- **WHEN** a mesh contains distinct vertices sharing identical (x, y, z) coordinates within epsilon
- **THEN** the system merges them into a single vertex and remaps face indices to reference the unified vertex

#### Scenario: Custom weld tolerance applied
- **WHEN** a user specifies a non-default epsilon distance tolerance
- **THEN** vertices within that distance are merged while vertices separated by more than epsilon remain distinct

### Requirement: Degenerate Face Removal
The system SHALL detect and remove degenerate triangles from the mesh that have collapsed to fewer than 3 distinct vertex indices (where two or more vertices coincide). The system SHALL preserve non-collapsed triangles forming part of a continuous surface to prevent creating open boundary edges or non-manifold holes.

#### Scenario: Collapsed triangles removed
- **WHEN** a triangle has two or three identical vertex indices after welding
- **THEN** the degenerate triangle is discarded from the face list

#### Scenario: Preservation of surface continuity
- **WHEN** a triangle has three distinct vertex indices connected to adjacent surface triangles
- **THEN** the triangle is retained, ensuring that connected boundary edges remain closed and no artificial holes are created

### Requirement: Duplicate and Opposing Face Removal
The system SHALL detect and eliminate duplicate triangle facets that share the identical set of three vertex indices after welding. If two facets share identical vertex indices with the same cyclic winding order (strict duplicate), the system SHALL discard the redundant facet. If two facets share identical vertex indices with opposite winding order (opposing / back-to-back zero-thickness faces), the system SHALL eliminate both opposing facets to heal non-manifold edge degrees toward manifold degree 2. The detection and grouping of duplicate and opposing facets SHALL utilize parallel sorting and chunk processing to accelerate execution on multi-core systems while preserving deterministic facet selection.

#### Scenario: Strict duplicate triangles removed
- **WHEN** a mesh contains two or more triangles with identical vertex indices in the same cyclic winding order
- **THEN** all but one duplicate triangle are discarded, preserving a single canonical surface facet

#### Scenario: Opposing back-to-back triangle pair removed
- **WHEN** a mesh contains two triangles referencing the exact same three vertices with opposing cyclic winding orders
- **THEN** both opposing triangles are removed, reducing the incident edge degrees and removing phantom interior zero-thickness boundaries

### Requirement: Non-Manifold Internal Sheet Removal
The system SHALL detect and remove non-manifold internal sheets/fins from the mesh. A non-manifold internal sheet is defined as a connected patch of triangles whose constituent faces are coplanar and all of whose boundary edges connect to non-manifold edges of degree 3 or greater in the enclosing mesh. Removing these sheets SHALL not introduce any open boundary edges (degree 1) into the enclosing surface shell.

#### Scenario: Floating internal wedge sheets removed
- **WHEN** a mesh contains interior planar sheets attached only at non-manifold boundaries to an outer solid shell
- **THEN** the system removes all triangles belonging to those internal sheets, reducing the boundary edge degrees toward 2-manifold degree 2 and leaving no open boundary edges

#### Scenario: Watertight manifold surface preserved
- **WHEN** a mesh is already 2-manifold or contains no internal sheets meeting the criteria
- **THEN** no triangles are removed by the internal sheet removal pass

### Requirement: Boundary Edge Loop Hole Capping
The system SHALL identify closed planar boundary loops formed by open boundary edges (edges incident to exactly 1 triangle) and triangulate the interior of each boundary loop when the number of vertices in the loop is below a configurable or safe threshold (e.g. up to 100 vertices) without collapsing vertices or reducing mesh geometric resolution.

#### Scenario: Small planar triangular or polygonal hole capped
- **WHEN** a mesh contains an open boundary loop of degree-1 edges forming a closed polygon
- **THEN** the system generates cap triangles spanning the boundary loop with winding order consistent with adjacent boundary faces, closing the opening

#### Scenario: Complex or non-planar open boundaries preserved
- **WHEN** an open boundary cannot form a closed loop or exceeds the capping threshold
- **THEN** existing geometry is preserved without distortion and no artificial degeneracies are introduced

### Requirement: Normal Orientation Unification
The system SHALL analyze the shared edges between adjacent triangles and reorient face vertex ordering (winding order) to ensure coherent outward-pointing normals across connected components. For closed watertight connected components, the system SHALL compute the signed volume and, if the signed volume is negative, flip all facet winding orders in the component to guarantee outward-pointing normals. For open components, the system SHALL verify orientation against extreme boundary vertices. Signed volume calculations, centroid evaluations, and batch facet flipping SHALL be executed in parallel using thread-level data reductions across mesh triangles.

#### Scenario: Inverted adjacent facet corrected
- **WHEN** two connected triangles share an edge with conflicting winding orders
- **THEN** the system flips the winding order of the inconsistent triangle to match its neighbor

#### Scenario: Inverted closed shell flipped outward
- **WHEN** a closed connected component has internally consistent winding but a negative signed volume (pointing inward)
- **THEN** the system reverses the winding order of all triangles in the component so that the signed volume is positive and normals point outward

### Requirement: Repair Report Diagnostics
The repair pipeline SHALL collect and return numerical diagnostic metrics detailing the operations performed (number of vertices welded, degenerate faces removed, duplicate faces removed, non-manifold internal faces removed, holes capped, normals flipped, and triangles simplified).

#### Scenario: Diagnostics recorded accurately
- **WHEN** a repair pass completes
- **THEN** a report containing vertex reduction count, degenerate face count, duplicate face count, internal face count, holes capped count, flipped normal count, and simplified triangle count is produced

### Requirement: Max Repair Profile
The repair system SHALL provide a `max` repair profile (`RepairLevel::Max`). For meshes with more than 1,000,000 triangles, the system SHALL directly trigger QEM mesh simplification with the `extra-high` preset. For meshes with 1,000,000 triangles or fewer, the system SHALL first execute the `light` repair profile; if the mesh still contains non-manifold edges, residual boundary openings, or topological defects, the system SHALL automatically trigger QEM mesh simplification as a fallback repair mechanism.

#### Scenario: Direct simplification for massive meshes
- **WHEN** a mesh with more than 1,000,000 triangles is processed with `--repair max`
- **THEN** the system triggers QEM simplification directly using the `extra-high` preset before finalizing

#### Scenario: Fallback simplification on unresolved defects
- **WHEN** a mesh with at most 1,000,000 triangles fails to heal fully under the `light` profile (leaving defects) under `--repair max`
- **THEN** the system triggers QEM simplification as an automatic fallback

#### Scenario: Light profile sufficiency bypasses simplification
- **WHEN** a mesh with at most 1,000,000 triangles is successfully repaired to a clean manifold state by the initial `light` pass under `--repair max`
- **THEN** the fallback simplification step is not executed

### Requirement: Post-Simplification Realignment Pass
Whenever a simplification pass is executed during repair, the system SHALL automatically apply a final `light` pipeline pass (vertex welding, degenerate cleanup, and normal unification) to the decimated mesh to guarantee aligned facet orientations and outward normal consistency.

#### Scenario: Re-meshed object cleaned and oriented
- **WHEN** a mesh undergoes QEM simplification
- **THEN** a final pass welds coincident vertices and unifies facet normal winding outward
