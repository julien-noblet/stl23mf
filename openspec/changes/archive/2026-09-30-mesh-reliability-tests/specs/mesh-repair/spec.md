# Spec Delta

## MODIFIED Requirements

### Requirement: Robust Ear-Clipping Hole Triangulation
The system SHALL detect boundary loops of open edges (degree 1) of arbitrary length, split self-touching (figure-8 / bowtie) loops into simple loops at shared contact vertices, project each loop onto its best-fit plane, and triangulate the interior using ear clipping to guarantee valid winding and prevent self-intersection. The triangulation algorithm SHALL incorporate an iteration and progress guard that terminates processing if no valid ear can be clipped within a bounded number of iterations, preventing infinite loops on pathological, non-planar, or self-intersecting boundary polygons.

#### Scenario: Large concave boundary loop capped
- **WHEN** a boundary loop with over 256 vertices and concave perimeter is identified
- **THEN** the system triangulates the opening via ear clipping without introducing self-intersecting faces

#### Scenario: Pinched figure-8 boundary loop decomposed and capped
- **WHEN** a boundary loop touches itself at an intermediate vertex forming a figure-8
- **THEN** the system decomposes the loop into distinct simple cycles and caps each cycle independently

#### Scenario: Pathological non-planar loop terminates gracefully
- **WHEN** a boundary loop is twisted or degenerate such that no remaining polygon ear meets planar clipping criteria
- **THEN** the hole capper terminates gracefully via iteration guard without entering an infinite loop or hanging the process

### Requirement: Ultra Repair Profile
The repair system SHALL provide an `ultra` repair profile (`RepairLevel::Ultra`). The `ultra` repair profile SHALL first apply standard `max` repair to the input mesh. If `max` repair achieves an edge-manifold watertight surface (`is_watertight = true`), the system SHALL retain the `max` result and bypass volumetric reconstruction. If the mesh remains non-manifold after `max`, the system SHALL execute volumetric reconstruction (pre-simplification via QEM on meshes exceeding 1,000,000 triangles, Signed Distance Field computation, and 2-manifold surface extraction). If the mesh has zero volume or degenerate bounding box extent ($ext \le 10^{-6}$), or if the volumetric reconstruction yields an inferior topological score or fewer triangles than `max`, the system SHALL automatically rollback and retain the `max` candidate.

#### Scenario: Volumetric healing of massive non-manifold composite
- **WHEN** a complex multi-shell mesh with 6,000,000 triangles is processed with `--repair ultra` and `max` repair leaves boundary defects
- **THEN** the mesh is pre-decimated via QEM, voxelized into an SDF grid, and remeshed into a 100% watertight 2-manifold with 0 open edges and 0 non-manifold edges

#### Scenario: Ultra bypasses voxelization when max succeeds
- **WHEN** a user executes conversion with `--repair ultra` on a mesh that becomes watertight under `max` repair
- **THEN** the system retains the `max` repair result and does not execute voxelization

#### Scenario: Ultra rolls back to max if voxelization degrades result
- **WHEN** voxelization under `--repair ultra` produces more defect edges or an empty mesh compared to `max`
- **THEN** the system reverts to the `max` repair result

#### Scenario: Ultra guards against flat or zero-extent geometry
- **WHEN** `--repair ultra` is run on a flat 2D sheet with zero thickness ($Z\text{ extent} = 0$)
- **THEN** the system detects the degenerate dimension, bypasses volumetric voxel remeshing safely, and rolls back to `max` without panicking or allocating unbounded grid memory
