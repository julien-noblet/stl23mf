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

### Requirement: Coplanar Facet Decimation without Edge Collapse
The system SHALL support planar decimation by clustering adjacent facets whose unit face normal vectors deviate by no more than a configurable angular threshold $\theta_{\text{planar}}$ (defaulting to 0.5 degrees). For each coplanar cluster, all boundary edges (edges bordering non-coplanar facets, open boundaries, or hole contours) and their incident vertices SHALL remain immutable and strictly preserved. The system SHALL eliminate internal coplanar vertices and retriangulate the planar cluster boundary without moving or collapsing any boundary or sharp feature edges.

#### Scenario: Subdivided flat plane simplification
- **WHEN** planar decimation is performed on a planar surface containing internal tessellation vertices
- **THEN** all internal vertices are removed and the perimeter boundary is retriangulated, reducing triangle count while keeping the perimeter edges and vertex coordinates identical

#### Scenario: Boundary and crease preservation
- **WHEN** a mesh features sharp edges or boundary holes adjacent to planar areas
- **THEN** planar decimation leaves the boundary vertices and sharp edge contours unchanged without introducing rounding or displacement

#### Scenario: Normal deviation threshold filter
- **WHEN** two adjacent facets have normal vectors differing by more than the specified `--planar-angle` threshold
- **THEN** they are assigned to distinct clusters and their shared edge is treated as a preserved boundary edge

### Requirement: Early Pipeline Simplification Execution
When mesh simplification (planar decimation or QEM decimation) is requested, the system SHALL execute the simplification stage immediately following initial vertex welding and degenerate face removal, prior to multi-pass hole capping, seam splitting, or non-manifold decoupling passes. Subsequent repair stages SHALL operate upon the decimated mesh geometry.

#### Scenario: Simplification precedes advanced hole capping
- **WHEN** planar simplification is requested alongside repair levels `medium`, `max`, or `extra`
- **THEN** planar decimation executes before advanced hole capping and topological decoupling, reducing triangle density prior to repair operations

#### Scenario: Mesh repair on simplified topology
- **WHEN** a mesh is simplified early in the pipeline
- **THEN** subsequent repair passes verify manifoldness, cap residual boundary holes, and unify normals on the simplified mesh

