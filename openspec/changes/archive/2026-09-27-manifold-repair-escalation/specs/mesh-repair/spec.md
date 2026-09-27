# Spec Delta: mesh-repair

## ADDED Requirements

### Requirement: Manifold Diagnostic Health Assessment
The system SHALL provide a diagnostic evaluation function that analyzes a mesh and returns a structured `MeshHealth` report containing:
1. Whether the mesh is an edge-manifold watertight surface (every edge shared by exactly 2 faces).
2. The count of open boundary edges (degree 1).
3. The count of non-manifold edges (degree >= 3).
4. The count of connected shells / components.
5. The count of inverted or conflicting normals.

#### Scenario: Clean watertight mesh evaluation
- **WHEN** a mesh forming a closed volume with all edges of degree 2 is evaluated
- **THEN** the diagnostic reports watertight status as true, 0 open boundary edges, and 0 non-manifold edges

#### Scenario: Open mesh with holes and non-manifold edges evaluated
- **WHEN** a mesh with open boundaries and T-junctions or pinched faces is evaluated
- **THEN** the diagnostic reports watertight status as false with accurate positive counts for open edges and non-manifold edges

### Requirement: Incremental Pipeline Repair Escalation
The repair pipeline SHALL support incremental execution on an existing in-memory mesh, applying only the supplementary repairs of higher profiles (`Medium` after `Light`, `Max` after `Medium`, or `Simplify` after `Max`) without re-running earlier completed passes from scratch.

#### Scenario: Incremental medium escalation on light repaired mesh
- **WHEN** a mesh that has undergone light repair is escalated to medium repair
- **THEN** the system applies island pruning and seam splitting directly to the mesh without repeating initial vertex welding or duplicate face searches

#### Scenario: Incremental simplification on max repaired mesh
- **WHEN** a mesh that has undergone max repair is escalated to simplification
- **THEN** the system applies QEM simplification and a realignment pass directly to the max-repaired mesh
