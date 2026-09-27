# Spec Delta: mesh-simplification

## MODIFIED Requirements

### Requirement: Topological Invariant Safety
The system SHALL verify topological invariants before executing any edge collapse, rejecting candidate collapses that would invert adjacent facet normal vectors, alter boundary loop topology, create non-manifold or degenerate zero-volume elements, or produce self-intersecting folds. The system SHALL prevent collapsing edges incident to non-manifold vertices or boundaries unless both vertices belong to the same boundary and the collapse preserves the boundary topology (Link Condition).

#### Scenario: Inversion prevention
- **WHEN** collapsing an edge would flip the normal of an adjacent triangle by more than the allowed threshold
- **THEN** the collapse is rejected and alternative edges in the priority queue are considered

#### Scenario: Non-manifold seam vertex preservation
- **WHEN** an edge collapse candidate is incident to a vertex on a non-manifold edge or seam junction
- **THEN** the collapse is rejected to preserve seam topology and prevent creating inconsistent winding orders
