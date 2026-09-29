# Spec Delta

## MODIFIED Requirements

### Requirement: Candidate Evaluation and Rollback to Best Repair Result
The repair system SHALL evaluate mesh candidates across repair passes using an objective topological penalty metric:
- A watertight manifold mesh (`is_watertight = true` and `triangles > 0`) SHALL be strictly superior to any non-watertight mesh.
- For non-watertight meshes, a penalty score SHALL be computed as `(non_manifold_edges * 2) + open_edges`, where a lower score indicates a superior topological state.
- In case of a tie in penalty scores, the system SHALL strictly prefer the candidate produced by the lower repair level to minimize geometric modification of the original model.
- Any candidate resulting in an empty mesh (`triangles == 0` or `total_edges == 0`) SHALL be strictly disqualified, and SHALL NEVER be evaluated as strictly better than any other candidate regardless of tier rank.

#### Scenario: Watertight candidate preferred over non-watertight
- **WHEN** a repair pass produces an edge-manifold watertight mesh and another produces a non-watertight mesh
- **THEN** the system identifies the watertight candidate as superior regardless of triangle count

#### Scenario: Fewer defect edges preferred among non-watertight candidates
- **WHEN** Candidate A has 2 non-manifold edges and 4 open edges (score: 8) and Candidate B has 0 non-manifold edges and 5 open edges (score: 5)
- **THEN** Candidate B is selected as superior

#### Scenario: Tie-breaker prefers lower repair level
- **WHEN** Candidate A from level `medium` has 4 open edges and Candidate B from level `max` has 4 open edges
- **THEN** Candidate A is retained to minimize geometric modification

#### Scenario: Disqualified empty mesh candidate
- **WHEN** Candidate A has 0 triangles or 0 edges and Candidate B has positive triangles and edges
- **THEN** Candidate A is rejected as disqualified and cannot supersede Candidate B, even if Candidate A is from an earlier repair tier
