# Spec Delta: Mesh Repair

## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: Repair Report Diagnostics
The repair pipeline SHALL collect and return numerical diagnostic metrics detailing the operations performed (number of vertices welded, degenerate faces removed, duplicate faces removed, non-manifold internal faces removed, holes capped, normals flipped, and triangles simplified).

#### Scenario: Diagnostics recorded accurately
- **WHEN** a repair pass completes
- **THEN** a report containing vertex reduction count, degenerate face count, duplicate face count, internal face count, holes capped count, flipped normal count, and simplified triangle count is produced
