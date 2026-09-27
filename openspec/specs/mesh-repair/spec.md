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

### Requirement: Non-Manifold Internal Sheet Removal
The system SHALL detect and remove non-manifold internal sheets/fins from the mesh. A non-manifold internal sheet is defined as a connected patch of triangles whose constituent faces are coplanar and all of whose boundary edges connect to non-manifold edges of degree 3 or greater in the enclosing mesh. Removing these sheets SHALL not introduce any open boundary edges (degree 1) into the enclosing surface shell.

#### Scenario: Floating internal wedge sheets removed
- **WHEN** a mesh contains interior planar sheets attached only at non-manifold boundaries to an outer solid shell
- **THEN** the system removes all triangles belonging to those internal sheets, reducing the boundary edge degrees toward 2-manifold degree 2 and leaving no open boundary edges

#### Scenario: Watertight manifold surface preserved
- **WHEN** a mesh is already 2-manifold or contains no internal sheets meeting the criteria
- **THEN** no triangles are removed by the internal sheet removal pass

### Requirement: Normal Orientation Unification
The system SHALL analyze the shared edges between adjacent triangles and reorient face vertex ordering (winding order) to ensure coherent outward-pointing normals across connected components.

#### Scenario: Inverted adjacent facet corrected
- **WHEN** two connected triangles share an edge with conflicting winding orders
- **THEN** the system flips the winding order of the inconsistent triangle to match its neighbor

### Requirement: Repair Report Diagnostics
The repair pipeline SHALL collect and return numerical diagnostic metrics detailing the operations performed (number of vertices welded, faces removed, non-manifold internal faces removed, and normals flipped).

#### Scenario: Diagnostics recorded accurately
- **WHEN** a repair pass completes
- **THEN** a report containing vertex reduction count, degenerate face count, internal face count, and flipped normal count is produced
