# Feature Specification: Conditional Mesh Repair (stl23mf)

**Feature Branch**: `002-conditional-mesh-repair`

**Created**: 2026-07-19

**Status**: Draft

**Input**: User description: "Avant de convertir un fichier STL en 3MF, on doit controler s'il est cassé ou non. on ne tentes une réparation "QUE" si le fichier a un défaut. De plus on ne corrige que le type d'erreur. Voici une liste d'erreurs fournie par FormWare d'un fichier de test: -> Analyzing file --> 16 Naked edges --> 4 Planar holes --> 0 Non-Planar holes --> 0 Non-Manifold edges --> 0 Inverted normals --> 0 Duplicate faces --> 0 Degenerate faces --> 0 Disjoint shells"

## Clarifications

### Session 2026-07-19
- Q: How should the CLI behave when the post-repair validation pass detects that targeted defects could not be resolved (i.e. remaining defects > 0)? → A: Log errors, do NOT write the output file, and exit with a non-zero exit code (failure).
- Q: How should the CLI behave when an invalid error type is provided to `--repair-only`? → A: Log a fatal error, exit immediately with a non-zero exit code, and display a list of valid error types.
- Q: How should selective repair behave when multiple dependent errors are present, but only one is enabled via `--repair-only`? → A: Log a fatal error and exit immediately with a non-zero exit code, explaining that the requested repair is blocked by unselected defects.
- Q: How should voxel fallback behave under selective repair, given that voxel remeshing is global? → A: Allow global voxel remeshing, but log a warning that non-selected error types were also repaired due to the global fallback.
- Q: For multi-part/assembly 3MF files, should the pre-repair analysis and conditional skip checks be performed per individual object, or globally for the entire assembly? → A: Analyze and conditionally repair each object in the assembly independently; bypass repair for clean objects.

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
- **FR-006**: The system MUST support CLI overrides to selectively enable/disable specific repairs via a `--repair-only` flag (e.g., `--repair-only planar-holes,naked-edges`). If an unrecognized or invalid error type is passed to `--repair-only`, the system MUST log a fatal error, print a list of valid error types, and exit immediately with a non-zero exit code (failure).
- **FR-007**: The system MUST perform a post-repair validation pass. If any targeted defects remain unresolved after repair, the system MUST log a fatal error, MUST NOT write the output file, and MUST exit with a non-zero exit code (failure).
- **FR-008**: The system MUST log a fatal error and exit immediately with a non-zero exit code (failure) if a requested repair (specified via `--repair-only`) is topologically blocked by another detected defect category that is not enabled for repair.
- **FR-009**: For multi-object 3MF assembly files, the pre-repair analysis and conditional repair skip check MUST be performed independently for each object in the assembly. Clean objects MUST bypass repair, and only objects with detected defects MUST undergo repair.

### Key Entities

- **Defect Inventory**: A data structure containing the count of detected issues for each of the 8 error categories.
- **Analysis Engine**: The module responsible for traversing the mesh topology to detect and count geometric issues.
- **Selective Repair Pipeline**: The controller that conditionally dispatches the mesh to specific repair sub-modules (topological, normal-flipping, degenerate-removal, or voxelization) based on the Defect Inventory.

### Detailed Defect & Performance Metrics

#### 1. Mathematical Definitions and Tolerances
*   **Duplicate Faces**: Triangles that share the exact same three vertex indices, order-independent (e.g., $\{u, v, w\}$).
*   **Degenerate Faces**: Triangles with near-zero area. Classified as degenerate if the cross-product magnitude of its edges is $< 10^{-12}$ or if any vertex indices are duplicated (collinear or coincident vertices).
*   **Planar vs. Non-Planar Holes**: A boundary loop (closed cycle of naked edges) is classified as a Planar Hole if all its vertices lie within $10^{-4}$ distance units of the plane fitted to the first three non-collinear vertices of the loop. Loops exceeding this tolerance are Non-Planar Holes.
*   **Inverted Normals**: Inconsistently oriented triangles sharing a manifold edge. An edge $(u, v)$ shared by two triangles is consistently oriented if one triangle traverses it as $u \rightarrow v$ and the other traverses it as $v \rightarrow u$. If both traverse the edge in the same direction, one normal is inverted.
*   **Disjoint Shells**: Separate connected components in the face-adjacency graph. A face-adjacency graph connects two faces if they share a manifold edge. The count of disjoint shells is $\max(0, \text{components} - 1)$.
*   **Overlapping Defects**: If multiple issues overlap on the same geometric element, they are processed in order of dependency and each defect category is counted independently.

#### 2. CLI Execution & Precedence Rules
*   **CLI Exit Codes**:
    *   `0`: Success (mesh repaired successfully, or clean mesh bypassed repair).
    *   `1`: General failure (filesystem error, invalid path, IO errors).
    *   `2`: Invalid CLI arguments or conflicting options (e.g. unrecognized type passed to `--repair-only` or conflicting flag combinations).
    *   `3`: Dependent defect conflict (requested repair is blocked by unselected upstream defect).
    *   `4`: Repair validation failure (targeted defects remained after repair pipeline ran).
*   **Conflicting Options Precedence**: If conflicting arguments are provided (such as selecting a repair via `--repair-only` while globally disabling that repair type), the CLI must log a fatal error and exit immediately with code `2`.

#### 3. Performance & Resource Benchmarks
*   **Check Time Baseline**: The performance goal of $< 1$ second pre-repair check must be met on a modern 8-core CPU (equivalent to AMD Ryzen 7 or Intel Core i7) for a standard 10MB STL reference model.
*   **Zero Heap Allocation**: During the defect check pass on a clean mesh, the system must not perform any additional heap allocations (excluding the memory required to hold the initial input mesh structure).
*   **80% Time Reduction**: The 80% reduction in processing time for clean files is verified using a 10MB manifold STL reference model compared against running the full repair pipeline.
*   **RAM Clamp Limits**: When running parallel defect diagnostics, the system must clamp its peak memory footprint below the system's `MemAvailable` to prevent Out-Of-Memory (OOM) failures.


## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Valid (defect-free) STL files bypass the repair pipeline entirely, resulting in at least an 80% reduction in processing time compared to running the full repair pipeline.
- **SC-002**: The defect detection counts MUST match the reference counts from industrial mesh tools (e.g., Netfabb or FormWare) with 100% accuracy on standard validation models.
- **SC-003**: The repair pipeline only modifies the geometric aspects of the mesh that correspond to detected defects (e.g., no vertex coordination modifications if only inverted normals are detected).

## Assumptions

- **A-001**: A mesh is considered "defect-free" if the count for all 8 categories in the pre-repair analysis is exactly 0.
- **A-002**: To prevent dependencies between repairs from causing secondary errors, the selective repair routines are executed in a deterministic order: first degenerate/duplicate removal, then non-manifold edge resolution, followed by hole filling, normal correction, and shell reconciliation. If a requested repair is blocked by an unselected upstream defect, the operation fails fast.
- **A-003**: If a defect cannot be repaired topologically, the system will only fall back to voxel remeshing if the relevant defect type is enabled for repair and the fallback is not disabled. Because voxel remeshing is a global operation, it will repair all defects on the mesh, and the system will log a warning that non-selected error types were also repaired.
