# Spec Delta

## ADDED Requirements

### Requirement: Non-Manifold Internal Sheet Removal
The system SHALL detect and remove non-manifold internal sheets/fins from the mesh. A non-manifold internal sheet is defined as a connected patch of triangles whose constituent faces are coplanar and all of whose boundary edges connect to non-manifold edges of degree 3 or greater in the enclosing mesh. Removing these sheets SHALL not introduce any open boundary edges (degree 1) into the enclosing surface shell.

#### Scenario: Floating internal wedge sheets removed
- **WHEN** a mesh contains interior planar sheets attached only at non-manifold boundaries to an outer solid shell
- **THEN** the system removes all triangles belonging to those internal sheets, reducing the boundary edge degrees toward 2-manifold degree 2 and leaving no open boundary edges

#### Scenario: Watertight manifold surface preserved
- **WHEN** a mesh is already 2-manifold or contains no internal sheets meeting the criteria
- **THEN** no triangles are removed by the internal sheet removal pass

## MODIFIED Requirements

### Requirement: Repair Report Diagnostics
The repair pipeline SHALL collect and return numerical diagnostic metrics detailing the operations performed (number of vertices welded, faces removed, non-manifold internal faces removed, and normals flipped).

#### Scenario: Diagnostics recorded accurately
- **WHEN** a repair pass completes
- **THEN** a report containing vertex reduction count, degenerate face count, internal face count, and flipped normal count is produced
