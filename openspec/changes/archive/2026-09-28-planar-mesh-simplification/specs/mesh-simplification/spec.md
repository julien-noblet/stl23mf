# Spec Delta

## ADDED Requirements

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
