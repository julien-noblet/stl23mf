# Spec Delta: mesh-repair

## ADDED Requirements

### Requirement: Duplicate and Opposing Face Removal
The system SHALL detect and eliminate duplicate triangle facets that share the identical set of three vertex indices after welding. If two facets share identical vertex indices with the same cyclic winding order (strict duplicate), the system SHALL discard the redundant facet. If two facets share identical vertex indices with opposite winding order (opposing / back-to-back zero-thickness faces), the system SHALL eliminate both opposing facets to heal non-manifold edge degrees toward manifold degree 2.

#### Scenario: Strict duplicate triangles removed
- **WHEN** a mesh contains two or more triangles with identical vertex indices in the same cyclic winding order
- **THEN** all but one duplicate triangle are discarded, preserving a single canonical surface facet

#### Scenario: Opposing back-to-back triangle pair removed
- **WHEN** a mesh contains two triangles referencing the exact same three vertices with opposing cyclic winding orders
- **THEN** both opposing triangles are removed, reducing the incident edge degrees and removing phantom interior zero-thickness boundaries

### Requirement: Boundary Edge Loop Hole Capping
The system SHALL identify closed planar boundary loops formed by open boundary edges (edges incident to exactly 1 triangle) and triangulate the interior of each boundary loop when the number of vertices in the loop is below a configurable or safe threshold (e.g. up to 100 vertices) without collapsing vertices or reducing mesh geometric resolution.

#### Scenario: Small planar triangular or polygonal hole capped
- **WHEN** a mesh contains an open boundary loop of degree-1 edges forming a closed polygon
- **THEN** the system generates cap triangles spanning the boundary loop with winding order consistent with adjacent boundary faces, closing the opening

#### Scenario: Complex or non-planar open boundaries preserved
- **WHEN** an open boundary cannot form a closed loop or exceeds the capping threshold
- **THEN** existing geometry is preserved without distortion and no artificial degeneracies are introduced

## MODIFIED Requirements

### Requirement: Normal Orientation Unification
The system SHALL analyze the shared edges between adjacent triangles and reorient face vertex ordering (winding order) to ensure coherent outward-pointing normals across connected components. For closed watertight connected components, the system SHALL compute the signed volume and, if the signed volume is negative, flip all facet winding orders in the component to guarantee outward-pointing normals. For open components, the system SHALL verify orientation against extreme boundary vertices.

#### Scenario: Inverted adjacent facet corrected
- **WHEN** two connected triangles share an edge with conflicting winding orders
- **THEN** the system flips the winding order of the inconsistent triangle to match its neighbor

#### Scenario: Inverted closed shell flipped outward
- **WHEN** a closed connected component has internally consistent winding but a negative signed volume (pointing inward)
- **THEN** the system reverses the winding order of all triangles in the component so that the signed volume is positive and normals point outward

### Requirement: Repair Report Diagnostics
The repair pipeline SHALL collect and return numerical diagnostic metrics detailing the operations performed (number of vertices welded, degenerate faces removed, duplicate faces removed, non-manifold internal faces removed, holes capped, and normals flipped).

#### Scenario: Diagnostics recorded accurately
- **WHEN** a repair pass completes
- **THEN** a report containing vertex reduction count, degenerate face count, duplicate face count, internal face count, holes capped count, and flipped normal count is produced
