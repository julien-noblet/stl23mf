# mesh-repair Specification

## Purpose

Provides algorithms to repair mesh topology, heal non-manifold defects, weld coincident vertices, and enforce consistent normal orientations.

## Requirements

### Requirement: Vertex Welding
The system SHALL identify vertices that are within a specified distance tolerance (epsilon) and merge them into a single canonical vertex, updating all triangle face indices accordingly and removing unreferenced vertices.

#### Scenario: Duplicate coincident vertices merged
- **WHEN** a mesh contains distinct vertices sharing identical (x, y, z) coordinates within epsilon
- **THEN** the system merges them into a single vertex and remaps face indices to reference the unified vertex

#### Scenario: Custom weld tolerance applied
- **WHEN** a user specifies a non-default epsilon distance tolerance
- **THEN** vertices within that distance are merged while vertices separated by more than epsilon remain distinct

### Requirement: Degenerate Face Removal
The system SHALL detect and remove degenerate triangles from the mesh that have collapsed to fewer than 3 distinct vertex indices (where two or more vertices coincide). The system SHALL preserve non-collapsed triangles forming part of a continuous surface to prevent creating open boundary edges or non-manifold holes.

#### Scenario: Collapsed triangles removed
- **WHEN** a triangle has two or three identical vertex indices after welding
- **THEN** the degenerate triangle is discarded from the face list

#### Scenario: Preservation of surface continuity
- **WHEN** a triangle has three distinct vertex indices connected to adjacent surface triangles
- **THEN** the triangle is retained, ensuring that connected boundary edges remain closed and no artificial holes are created

### Requirement: Duplicate and Opposing Face Removal
The system SHALL detect and eliminate duplicate triangle facets that share the identical set of three vertex indices after welding. If two facets share identical vertex indices with the same cyclic winding order (strict duplicate), the system SHALL discard the redundant facet. If two facets share identical vertex indices with opposite winding order (opposing / back-to-back zero-thickness faces), the system SHALL eliminate both opposing facets to heal non-manifold edge degrees toward manifold degree 2. The detection and grouping of duplicate and opposing facets SHALL utilize parallel sorting and chunk processing to accelerate execution on multi-core systems while preserving deterministic facet selection.

#### Scenario: Strict duplicate triangles removed
- **WHEN** a mesh contains two or more triangles with identical vertex indices in the same cyclic winding order
- **THEN** all but one duplicate triangle are discarded, preserving a single canonical surface facet

#### Scenario: Opposing back-to-back triangle pair removed
- **WHEN** a mesh contains two triangles referencing the exact same three vertices with opposing cyclic winding orders
- **THEN** both opposing triangles are removed, reducing the incident edge degrees and removing phantom interior zero-thickness boundaries

### Requirement: Non-Manifold Internal Sheet Removal
The system SHALL detect and remove non-manifold internal sheets/fins from the mesh. A non-manifold internal sheet is defined as a connected patch of triangles whose constituent faces are coplanar and all of whose boundary edges connect to non-manifold edges of degree 3 or greater in the enclosing mesh. Removing these sheets SHALL not introduce any open boundary edges (degree 1) into the enclosing surface shell.

#### Scenario: Floating internal wedge sheets removed
- **WHEN** a mesh contains interior planar sheets attached only at non-manifold boundaries to an outer solid shell
- **THEN** the system removes all triangles belonging to those internal sheets, reducing the boundary edge degrees toward 2-manifold degree 2 and leaving no open boundary edges

#### Scenario: Watertight manifold surface preserved
- **WHEN** a mesh is already 2-manifold or contains no internal sheets meeting the criteria
- **THEN** no triangles are removed by the internal sheet removal pass

### Requirement: Boundary Edge Loop Hole Capping
The system SHALL identify closed planar boundary loops formed by open boundary edges (edges incident to exactly 1 triangle) and triangulate the interior of each boundary loop when the number of vertices in the loop is below a configurable or safe threshold (e.g. up to 100 vertices) without collapsing vertices or reducing mesh geometric resolution.

#### Scenario: Small planar triangular or polygonal hole capped
- **WHEN** a mesh contains an open boundary loop of degree-1 edges forming a closed polygon
- **THEN** the system generates cap triangles spanning the boundary loop with winding order consistent with adjacent boundary faces, closing the opening

#### Scenario: Complex or non-planar open boundaries preserved
- **WHEN** an open boundary cannot form a closed loop or exceeds the capping threshold
- **THEN** existing geometry is preserved without distortion and no artificial degeneracies are introduced

### Requirement: Normal Orientation Unification
The system SHALL analyze the shared edges between adjacent triangles and reorient face vertex ordering (winding order) to ensure coherent outward-pointing normals across connected components. For closed watertight connected components, the system SHALL compute the signed volume and, if the signed volume is negative, flip all facet winding orders in the component to guarantee outward-pointing normals. For open components, the system SHALL verify orientation against extreme boundary vertices. Signed volume calculations, centroid evaluations, and batch facet flipping SHALL be executed in parallel using thread-level data reductions across mesh triangles.

#### Scenario: Inverted adjacent facet corrected
- **WHEN** two connected triangles share an edge with conflicting winding orders
- **THEN** the system flips the winding order of the inconsistent triangle to match its neighbor

#### Scenario: Inverted closed shell flipped outward
- **WHEN** a closed connected component has internally consistent winding but a negative signed volume (pointing inward)
- **THEN** the system reverses the winding order of all triangles in the component so that the signed volume is positive and normals point outward

### Requirement: Repair Report Diagnostics
The repair pipeline SHALL collect and return numerical diagnostic metrics detailing the operations performed (number of vertices welded, degenerate faces removed, duplicate faces removed, non-manifold internal faces removed, holes capped, orphan island faces removed, seams split, normals flipped, and triangles simplified).

#### Scenario: Diagnostics recorded accurately
- **WHEN** a repair pass completes
- **THEN** a report containing vertex reduction count, degenerate face count, duplicate face count, internal face count, holes capped count, orphan faces removed count, seams split count, flipped normal count, and simplified triangle count is produced

### Requirement: Medium Repair Profile
The repair system SHALL provide a `medium` repair profile (`RepairLevel::Medium`). The `medium` repair profile SHALL execute the full suite of `light` repairs, followed by disconnected orphan island removal, universal non-manifold edge decoupling (for degree >= 3 and T-junctions), arbitrary-size boundary loop decomposition, and robust ear-clipping hole triangulation. The `medium` repair profile SHALL be strictly non-destructive and SHALL NOT trigger polygon simplification unless explicitly requested.

#### Scenario: Medium repair healing tangent shells and orphans
- **WHEN** a mesh containing orphan floating facets and degree-4 tangent seams is processed with `--repair medium`
- **THEN** orphan facets are discarded, seams are split into 2-manifold edges, and original surface resolution is preserved without decimation

#### Scenario: Medium repair triangulating large concave boundary loops
- **WHEN** a mesh containing boundary loops exceeding 64 vertices with concave or non-planar contours is processed with `--repair medium`
- **THEN** the system decomposes any self-intersecting loops and applies ear-clipping triangulation on best-fit planes to cap the holes

#### Scenario: Medium repair decoupling degree 3 T-junctions
- **WHEN** an internal partition meets a surface wall forming a non-manifold edge of degree 3
- **THEN** the system decouples the shared vertices, separating the component into independent 2-manifold edges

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

### Requirement: Post-Simplification Realignment Pass
Whenever a simplification pass is executed during repair, the system SHALL automatically apply a final `light` pipeline pass (vertex welding, degenerate cleanup, and normal unification) to the decimated mesh to guarantee aligned facet orientations and outward normal consistency.

#### Scenario: Re-meshed object cleaned and oriented
- **WHEN** a mesh undergoes QEM simplification
- **THEN** a final pass welds coincident vertices and unifies facet normal winding outward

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
The repair pipeline SHALL support incremental execution on an existing in-memory mesh, applying only the supplementary repairs of higher profiles (`Medium` after `Light`, `Max` after `Medium`, `Extra` after `Max`, or `Simplify` after `Extra`) without re-running earlier completed passes from scratch. Automated escalation sequences SHALL terminate at `Extra` (or `Simplify`); the `Ultra` volumetric reconstruction pipeline SHALL NOT be included in automated or interactive escalation chains and SHALL only be invoked when explicitly specified.

#### Scenario: Incremental medium escalation on light repaired mesh
- **WHEN** a mesh that has undergone light repair is escalated to medium repair
- **THEN** the system applies island pruning, non-manifold decoupling, and ear-clipping hole capping directly to the mesh without repeating initial vertex welding or duplicate face searches

#### Scenario: Incremental extra escalation on max repaired mesh
- **WHEN** a mesh that has undergone max repair is escalated to extra repair
- **THEN** the system applies boundary edge stitching and open-shell pruning without repeating earlier passes

#### Scenario: Incremental simplification on extra repaired mesh
- **WHEN** a mesh that has undergone extra repair is escalated to simplification
- **THEN** the system applies QEM simplification and a realignment pass directly to the extra-repaired mesh without invoking ultra reconstruction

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

### Requirement: Universal Non-Manifold Edge Decoupling
The system SHALL identify non-manifold edges of degree >= 3 (including degree-3 T-junctions and degree-5+ junctions), cluster incident faces according to normal continuity, and duplicate vertices along the edge to convert the non-manifold junction into independent degree-2 manifold edges.

#### Scenario: Degree 3 T-junction converted to 2-manifold
- **WHEN** three faces share a common edge
- **THEN** the system duplicates the edge vertices, assigns the two most coplanar faces to one edge and the third to an independent boundary or manifold pairing

### Requirement: Extra Repair Profile
The repair system SHALL provide an `extra` repair profile (`RepairLevel::Extra`). The `extra` repair profile SHALL execute all operations of the `max` profile, followed by adaptive boundary edge stitching across narrow gaps and open-shell relative surface area pruning.

#### Scenario: Healing unaligned boundary gaps
- **WHEN** two adjacent surface shells have open boundaries separated by less than a stitching distance threshold with mismatched tessellations
- **THEN** the system splits boundary edges and stitches the opening with a continuous triangle strip

#### Scenario: Pruning non-closing open surface shells
- **WHEN** a component remains non-manifold with open boundaries and comprises less than 0.1% of total mesh surface area
- **THEN** the system purges the open component to prevent residual non-manifold defects

### Requirement: Adaptive Boundary Edge Stitching
The system SHALL identify pairs of open boundary chains separated by a distance below a configurable stitching threshold, project vertices onto opposing segments, subdivide edges where appropriate, and weave a triangulated strip connecting the two boundaries.

#### Scenario: Zip-gap stitching across CAD seam cracks
- **WHEN** two sub-assemblies leave an unstitched seam crack of 0.05 mm
- **THEN** the system inserts matching vertices along the opposing edges and generates bridging triangles closing the seam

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
