# Feature Specification: Conditional Mesh Repair (stl23mf)

**Feature Branch**: `002-conditional-mesh-repair`

**Created**: 2026-07-19

**Status**: Draft

**Input**: User description: "Avant de convertir un fichier STL en 3MF, on doit controler s'il est cassé ou non. on ne tentes une réparation "QUE" si le fichier a un défaut. De plus on ne corrige que le type d'erreur. Voici une liste d'erreurs fournie par FormWare d'un fichier de test: -> Analyzing file --> 16 Naked edges --> 4 Planar holes --> 0 Non-Planar holes --> 0 Non-Manifold edges --> 0 Inverted normals --> 0 Duplicate faces --> 0 Degenerate faces --> 0 Disjoint shells"

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Defect-Based Conditional Repair (Priority: P1)

As a 3D printing operator, I want the converter to check my STL file for defects first and skip the repair pipeline if the file is clean, so that valid meshes are converted instantly without risk of geometric distortion.

**Why this priority**: Essential to avoid unnecessary processing, preventing degradation of valid models and improving throughput.

**Independent Test**: Convert a completely manifold STL file and verify that the execution log shows "No defects detected; skipping repair pipeline" and that the geometry is copied directly.

**Acceptance Scenarios**:

1. **Given** a valid STL file with no defects, **When** I run `stl23mf input.stl`, **Then** the pre-repair analysis pass returns 0 defects, the repair pipeline is completely bypassed, and the output `input.3mf` is created.
2. **Given** a broken STL file with planar holes, **When** I run `stl23mf input.stl`, **Then** the pre-repair analysis pass detects the holes, the repair pipeline is invoked, and a repaired `input.3mf` is created.

---

### User Story 2 - Selective Error Correction (Priority: P2)

As a 3D designer, I want the repair engine to only correct the specific types of errors detected (e.g., only fix planar holes if that is the only defect), so that other parts of my mesh design are left untouched.

**Why this priority**: Ensures minimal modification of the source mesh, preserving designer intent and preventing unwanted structural changes.

**Independent Test**: Convert a mesh containing only planar holes and verify that no vertex welding or normal reorientation routines are executed.

**Acceptance Scenarios**:

1. **Given** a mesh with only "Planar holes" detected, **When** I run conversion, **Then** only the planar hole filling algorithm is executed, and no other repair modules (such as voxelization or normal flipping) are run.
2. **Given** a mesh with "Naked edges" and "Degenerate faces" detected, **When** I run conversion, **Then** only boundary repair and degenerate removal are executed.

---

### User Story 3 - Detailed Diagnostic Reporting (Priority: P3)

As a QA automation engineer, I want to receive a structured diagnostic report of all detected defects in both human-readable console output and structured JSON logs, so that I can track mesh quality automatically.

**Why this priority**: Enables workflow integration and automated quality tracking for large batches of files.

**Independent Test**: Run `stl23mf input.stl --log-format json` on a mesh with 16 naked edges and 4 planar holes, and verify the JSON output contains the exact defect counts.

**Acceptance Scenarios**:

1. **Given** a mesh with defects, **When** I run conversion, **Then** the console outputs a FormWare-inspired diagnostic report listing the count of each of the 8 error categories.
2. **Given** `--log-format json` is enabled, **When** I run conversion, **Then** the log output contains a JSON object representing the defect counts under a `diagnostics` key.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The system MUST perform an analysis pass on every input mesh before any repair actions are taken to count and categorize defects.
- **FR-002**: The system MUST support detection of the following 8 error categories:
  - Naked edges (open boundary edges)
  - Planar holes (boundary loops lying on a single geometric plane)
  - Non-Planar holes (boundary loops that are not coplanar)
  - Non-Manifold edges (edges shared by more than two faces)
  - Inverted normals (inconsistently oriented triangles)
  - Duplicate faces (coincident triangles sharing the same vertices)
  - Degenerate faces (zero-area or collapsed triangles)
  - Disjoint shells (disconnected manifold components)
- **FR-003**: The system MUST skip all repair logic and write the output directly if the pre-repair analysis pass detects 0 defects across all 8 categories.
- **FR-004**: The system MUST execute only the specific repair routines required to correct the detected error categories (e.g., only call planar hole filling if planar holes are found).
- **FR-005**: The system MUST output the pre-repair analysis results in the console in a structured format:
  ```text
  Analyzing file
  --> [Count] Naked edges
  --> [Count] Planar holes
  --> [Count] Non-Planar holes
  --> [Count] Non-Manifold edges
  --> [Count] Inverted normals
  --> [Count] Duplicate faces
  --> [Count] Degenerate faces
  --> [Count] Disjoint shells
  ```
- **FR-006**: The system MUST support CLI overrides to selectively enable/disable specific repairs via a `--repair-only` flag (e.g., `--repair-only planar-holes,naked-edges`).
- **FR-007**: The system MUST perform a post-repair validation pass to verify that targeted defects have been resolved, logging any remaining uncorrected defects.

### Key Entities

- **Defect Inventory**: A data structure containing the count of detected issues for each of the 8 error categories.
- **Analysis Engine**: The module responsible for traversing the mesh topology to detect and count geometric issues.
- **Selective Repair Pipeline**: The controller that conditionally dispatches the mesh to specific repair sub-modules (topological, normal-flipping, degenerate-removal, or voxelization) based on the Defect Inventory.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Valid (defect-free) STL files bypass the repair pipeline entirely, resulting in at least an 80% reduction in processing time compared to running the full repair pipeline.
- **SC-002**: The defect detection counts MUST match the reference counts from industrial mesh tools (e.g., Netfabb or FormWare) with 100% accuracy on standard validation models.
- **SC-003**: The repair pipeline only modifies the geometric aspects of the mesh that correspond to detected defects (e.g., no vertex coordination modifications if only inverted normals are detected).

## Assumptions

- **A-001**: A mesh is considered "defect-free" if the count for all 8 categories in the pre-repair analysis is exactly 0.
- **A-002**: To prevent dependencies between repairs from causing secondary errors, the selective repair routines are executed in a deterministic order: first degenerate/duplicate removal, then non-manifold edge resolution, followed by hole filling, normal correction, and shell reconciliation.
- **A-003**: If a defect cannot be repaired topologically, the system will only fall back to voxel remeshing if the relevant defect type is enabled for repair and the fallback is not disabled.
