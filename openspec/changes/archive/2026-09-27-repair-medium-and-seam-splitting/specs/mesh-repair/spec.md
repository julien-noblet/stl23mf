# Spec Delta: mesh-repair

## MODIFIED Requirements

### Requirement: Max Repair Profile
The repair system SHALL provide a `max` repair profile (`RepairLevel::Max`). The `max` repair profile SHALL execute all operations of the `medium` repair profile (including vertex welding, degenerate cleanup, duplicate removal, internal sheet cleanup, boundary hole capping, island pruning, and seam splitting) followed by advanced hole triangulation. The `max` repair profile SHALL NOT automatically trigger QEM mesh simplification; simplification SHALL only occur if explicitly requested by the user.

#### Scenario: Direct simplification for massive meshes
- **WHEN** a mesh with more than 1,000,000 triangles is processed with `--repair max` without `--simplify`
- **THEN** the system applies max topological repairs without decimation, preserving all triangle resolution

#### Scenario: Fallback simplification on unresolved defects
- **WHEN** a mesh still contains residual defects under `--repair max` without explicit `--simplify`
- **THEN** the system preserves geometry and does not trigger fallback decimation

#### Scenario: Light profile sufficiency bypasses simplification
- **WHEN** a mesh is processed under `--repair max`
- **THEN** simplification is bypassed unless the user explicitly requested `--simplify` or `--decimate`

### Requirement: Repair Report Diagnostics
The repair pipeline SHALL collect and return numerical diagnostic metrics detailing the operations performed (number of vertices welded, degenerate faces removed, duplicate faces removed, non-manifold internal faces removed, holes capped, orphan island faces removed, seams split, normals flipped, and triangles simplified).

#### Scenario: Diagnostics recorded accurately
- **WHEN** a repair pass completes
- **THEN** a report containing vertex reduction count, degenerate face count, duplicate face count, internal face count, holes capped count, orphan faces removed count, seams split count, flipped normal count, and simplified triangle count is produced

## ADDED Requirements

### Requirement: Medium Repair Profile
The repair system SHALL provide a `medium` repair profile (`RepairLevel::Medium`). The `medium` repair profile SHALL execute the full suite of `light` repairs, followed by disconnected orphan island removal and tangent seam splitting. The `medium` repair profile SHALL be strictly non-destructive and SHALL NOT trigger polygon simplification unless explicitly requested.

#### Scenario: Medium repair healing tangent shells and orphans
- **WHEN** a mesh containing orphan floating facets and degree-4 tangent seams is processed with `--repair medium`
- **THEN** orphan facets are discarded, seams are split into 2-manifold edges, and original surface resolution is preserved without decimation

### Requirement: Disconnected Orphan Island Removal
The system SHALL identify connected components based on facet edge adjacency and discard components whose facet count is less than or equal to a configurable threshold (default: 4 faces).

#### Scenario: Isolated single triangle removed
- **WHEN** a mesh contains an isolated floating triangle or micro-patch disconnected from the main body
- **THEN** the system removes the isolated triangle, eliminating its open boundary edges

#### Scenario: Main solid bodies preserved
- **WHEN** a mesh contains valid solid bodies with facet counts exceeding the island threshold
- **THEN** the bodies are retained intact without modification

### Requirement: Tangent Seam Splitting
The system SHALL detect non-manifold edges of degree 4 where exactly two faces are oriented forward and two faces are oriented backward `(2 fwd, 2 bwd)` corresponding to tangent surface shells meeting along a seam. The system SHALL split the vertices along the seam and remap one pair of faces to duplicate vertices, converting the degree-4 edge into two distinct 2-manifold degree-2 edges.

#### Scenario: Degree 4 tangent seam split into two manifold edges
- **WHEN** two tangent shells share an edge of degree 4 with balanced `(2 fwd, 2 bwd)` winding
- **THEN** the system duplicates the seam vertices, reassigns one pair of faces to the new vertices, and converts the shared edge into two independent 2-manifold edges
