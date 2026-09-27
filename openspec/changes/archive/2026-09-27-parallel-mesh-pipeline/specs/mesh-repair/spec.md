# Spec Delta

## MODIFIED Requirements

### Requirement: Duplicate and Opposing Face Removal
The system SHALL detect and eliminate duplicate triangle facets that share the identical set of three vertex indices after welding. If two facets share identical vertex indices with the same cyclic winding order (strict duplicate), the system SHALL discard the redundant facet. If two facets share identical vertex indices with opposite winding order (opposing / back-to-back zero-thickness faces), the system SHALL eliminate both opposing facets to heal non-manifold edge degrees toward manifold degree 2. The detection and grouping of duplicate and opposing facets SHALL utilize parallel sorting and chunk processing to accelerate execution on multi-core systems while preserving deterministic facet selection.

#### Scenario: Strict duplicate triangles removed
- **WHEN** a mesh contains two or more triangles with identical vertex indices in the same cyclic winding order
- **THEN** all but one duplicate triangle are discarded, preserving a single canonical surface facet

#### Scenario: Opposing back-to-back triangle pair removed
- **WHEN** a mesh contains two triangles referencing the exact same three vertices with opposing cyclic winding orders
- **THEN** both opposing triangles are removed, reducing the incident edge degrees and removing phantom interior zero-thickness boundaries

### Requirement: Normal Orientation Unification
The system SHALL analyze the shared edges between adjacent triangles and reorient face vertex ordering (winding order) to ensure coherent outward-pointing normals across connected components. For closed watertight connected components, the system SHALL compute the signed volume and, if the signed volume is negative, flip all facet winding orders in the component to guarantee outward-pointing normals. For open components, the system SHALL verify orientation against extreme boundary vertices. Signed volume calculations, centroid evaluations, and batch facet flipping SHALL be executed in parallel using thread-level data reductions across mesh triangles.

#### Scenario: Inverted adjacent facet corrected
- **WHEN** two connected triangles share an edge with conflicting winding orders
- **THEN** the system flips the winding order of the inconsistent triangle to match its neighbor

#### Scenario: Inverted closed shell flipped outward
- **WHEN** a closed connected component has internally consistent winding but a negative signed volume (pointing inward)
- **THEN** the system reverses the winding order of all triangles in the component so that the signed volume is positive and normals point outward
