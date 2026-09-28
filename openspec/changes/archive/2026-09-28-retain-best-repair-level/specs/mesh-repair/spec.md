# Spec Delta

## ADDED Requirements

### Requirement: Candidate Evaluation and Rollback to Best Repair Result
The repair system SHALL evaluate mesh candidates across repair passes using an objective topological penalty metric:
- A watertight manifold mesh (`is_watertight = true` and `triangles > 0`) SHALL be strictly superior to any non-watertight mesh.
- For non-watertight meshes, a penalty score SHALL be computed as `(non_manifold_edges * 2) + open_edges`, where a lower score indicates a superior topological state.
- In case of a tie in penalty scores, the system SHALL strictly prefer the candidate produced by the lower repair level to minimize geometric modification of the original model.
- Any candidate resulting in an empty mesh (`triangles == 0`) SHALL be disqualified.

#### Scenario: Watertight candidate preferred over non-watertight
- **WHEN** a repair pass produces an edge-manifold watertight mesh and another produces a non-watertight mesh
- **THEN** the system identifies the watertight candidate as superior regardless of triangle count

#### Scenario: Fewer defect edges preferred among non-watertight candidates
- **WHEN** Candidate A has 2 non-manifold edges and 4 open edges (score: 8) and Candidate B has 0 non-manifold edges and 5 open edges (score: 5)
- **THEN** Candidate B is selected as superior

#### Scenario: Tie-breaker prefers lower repair level
- **WHEN** Candidate A from level `medium` has 4 open edges and Candidate B from level `max` has 4 open edges
- **THEN** Candidate A is retained to minimize geometric modification

## MODIFIED Requirements

### Requirement: Ultra Repair Profile
The repair system SHALL provide an `ultra` repair profile (`RepairLevel::Ultra`). The `ultra` repair profile SHALL first apply standard `max` repair to the input mesh. If `max` repair achieves an edge-manifold watertight surface (`is_watertight = true`), the system SHALL retain the `max` result and bypass volumetric reconstruction. If the mesh remains non-manifold after `max`, the system SHALL execute volumetric reconstruction (pre-simplification via QEM on meshes exceeding 1,000,000 triangles, Signed Distance Field computation, and 2-manifold surface extraction). If the volumetric reconstruction yields an inferior topological score or fewer triangles than `max`, the system SHALL automatically rollback and retain the `max` candidate.

#### Scenario: Volumetric healing of massive non-manifold composite
- **WHEN** a complex multi-shell mesh with 6,000,000 triangles is processed with `--repair ultra` and `max` repair leaves boundary defects
- **THEN** the mesh is pre-decimated via QEM, voxelized into an SDF grid, and remeshed into a 100% watertight 2-manifold with 0 open edges and 0 non-manifold edges

#### Scenario: Ultra bypasses voxelization when max succeeds
- **WHEN** a user executes conversion with `--repair ultra` on a mesh that becomes watertight under `max` repair
- **THEN** the system retains the `max` repair result and does not execute voxelization

#### Scenario: Ultra rolls back to max if voxelization degrades result
- **WHEN** voxelization under `--repair ultra` produces more defect edges or an empty mesh compared to `max`
- **THEN** the system reverts to the `max` repair result
