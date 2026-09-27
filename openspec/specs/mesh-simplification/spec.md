# mesh-simplification Specification

## Purpose

Enables controlled polygon decimation using Quadric Error Metrics (QEM) to simplify dense 3D meshes while preserving surface features and topological validity.

## Requirements

### Requirement: Quadric Error Metric Edge Collapse
The system SHALL simplify a triangle mesh by iteratively collapsing edges with minimal quadric geometric error, computing optimal collapsed vertex positions using symmetric quadric matrices derived from incident facet planes.

#### Scenario: Edge collapsed to optimal position
- **WHEN** an edge collapse is performed on a pair of vertices with valid invertible quadric sum
- **THEN** the edge is collapsed to the optimal point minimizing the quadric distance error, removing 2 degenerate triangles and updating adjacent facet connectivity

#### Scenario: Fallback position on singular quadric
- **WHEN** the quadric matrix sum is singular or non-invertible
- **THEN** the system evaluates endpoints and midpoint, selecting the position with the lowest quadric error

### Requirement: Detail Level Presets
The system SHALL support named detail level presets corresponding to maximum quadric error thresholds: `extra-high` (0.001 mm), `high` (0.01 mm), `medium` (0.1 mm), `low` (0.5 mm), and `extra-low` (1.0 mm). When simplification is requested without a specific preset name, the system SHALL default to `extra-high`.

#### Scenario: Default preset applied
- **WHEN** simplification is requested without specifying a preset name
- **THEN** the system uses `extra-high` with a maximum error threshold of 0.001 mm

#### Scenario: Custom preset threshold applied
- **WHEN** the user specifies a preset such as `medium`
- **THEN** edge collapses terminate when the smallest available edge collapse error exceeds 0.1 mm

### Requirement: Decimation Percentage Targeting
The system SHALL support specifying a target decimation percentage (between 0% and 100%), terminating edge collapses when the remaining triangle count reaches $\text{round}(\text{initial\_triangles} \times (100 - \text{decimate\_ratio}) / 100)$ or when no further valid collapses can be performed within error limits.

#### Scenario: Target triangle reduction reached
- **WHEN** a decimation ratio of 50% is requested on a mesh with 10,000 triangles
- **THEN** the system performs edge collapses until 5,000 triangles remain or no further valid collapses can be safely performed

### Requirement: Topological Invariant Safety
The system SHALL verify topological invariants before executing any edge collapse, rejecting candidate collapses that would invert adjacent facet normal vectors, alter boundary loop topology, create non-manifold or degenerate zero-volume elements, or produce self-intersecting folds. The system SHALL prevent collapsing edges incident to non-manifold vertices or boundaries unless both vertices belong to the same boundary and the collapse preserves the boundary topology (Link Condition).

#### Scenario: Inversion prevention
- **WHEN** collapsing an edge would flip the normal of an adjacent triangle by more than the allowed threshold
- **THEN** the collapse is rejected and alternative edges in the priority queue are considered

#### Scenario: Non-manifold seam vertex preservation
- **WHEN** an edge collapse candidate is incident to a vertex on a non-manifold edge or seam junction
- **THEN** the collapse is rejected to preserve seam topology and prevent creating inconsistent winding orders
