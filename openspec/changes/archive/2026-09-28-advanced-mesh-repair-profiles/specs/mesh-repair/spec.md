# Spec Delta: mesh-repair

## MODIFIED Requirements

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

### Requirement: Incremental Pipeline Repair Escalation
The repair pipeline SHALL support incremental execution on an existing in-memory mesh, applying only the supplementary repairs of higher profiles (`Medium` after `Light`, `Max` after `Medium`, `Extra` after `Max`, `Ultra` after `Extra`, or `Simplify` after `Ultra`) without re-running earlier completed passes from scratch.

#### Scenario: Incremental medium escalation on light repaired mesh
- **WHEN** a mesh that has undergone light repair is escalated to medium repair
- **THEN** the system applies island pruning, non-manifold decoupling, and ear-clipping hole capping directly to the mesh without repeating initial vertex welding or duplicate face searches

#### Scenario: Incremental simplification on max repaired mesh
- **WHEN** a mesh that has undergone max repair is escalated to simplification
- **THEN** the system applies QEM simplification and a realignment pass directly to the max-repaired mesh

#### Scenario: Incremental extra escalation on max repaired mesh
- **WHEN** a mesh that has undergone max repair is escalated to extra repair
- **THEN** the system applies boundary edge stitching and open-shell pruning without repeating earlier passes

#### Scenario: Incremental ultra escalation on extra repaired mesh
- **WHEN** a mesh that has undergone extra repair is escalated to ultra repair
- **THEN** the system applies pre-simplification, SDF voxelization, and dual contouring extraction to produce a watertight manifold mesh

## ADDED Requirements

### Requirement: Robust Ear-Clipping Hole Triangulation
The system SHALL detect boundary loops of open edges (degree 1) of arbitrary length, split self-touching (figure-8 / bowtie) loops into simple loops at shared contact vertices, project each loop onto its best-fit plane, and triangulate the interior using ear clipping to guarantee valid winding and prevent self-intersection.

#### Scenario: Large concave boundary loop capped
- **WHEN** a boundary loop with over 256 vertices and concave perimeter is identified
- **THEN** the system triangulates the opening via ear clipping without introducing self-intersecting faces

#### Scenario: Pinched figure-8 boundary loop decomposed and capped
- **WHEN** a boundary loop touches itself at an intermediate vertex forming a figure-8
- **THEN** the system decomposes the loop into distinct simple cycles and caps each cycle independently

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
The repair system SHALL provide an `ultra` repair profile (`RepairLevel::Ultra`). The `ultra` repair profile SHALL execute volumetric reconstruction. On meshes exceeding 1,000,000 triangles, the system SHALL first perform a preliminary QEM decimation pass to reduce triangle count and prevent memory exhaustion. The system SHALL compute an interior/exterior Signed Distance Field (SDF) on a sparse octree or block grid and extract a strictly closed 2-manifold surface via Dual Contouring or Marching Cubes.

#### Scenario: Volumetric healing of massive non-manifold composite
- **WHEN** a complex multi-shell mesh with 6,000,000 triangles is processed with `--repair ultra`
- **THEN** the mesh is pre-decimated via QEM, voxelized into an SDF grid, and remeshed into a 100% watertight 2-manifold with 0 open edges and 0 non-manifold edges
