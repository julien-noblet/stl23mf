# Feature Specification: STL to 3MF Converter (stl23mf)

**Feature Branch**: `001-stl-3mf-converter`

**Created**: 2026-05-12

**Status**: Draft

**Input**: User description: "Create an application (command, no GUI) called stl23mf. It convert STL Files into 3MF one. It also check for mesh issues and fix them. It can handle very large files. Can be parallized (with --parallel, on by default, and have --threads MAX_CPU by default). It cans also work on little devices like Raspberry Pi (with --low-memory). It can work on multiple OS like Windows, Linux, MacOS... To repair meshes, if no library exist expect the Microsoft 3DBuilder one, you have to create one! (This library work very well but have been removed in modern windows). It can handle multiple files in folders recursively."

## Clarifications

### Session 2026-05-12
- Q: CLI Input Syntax → A: Support both positional and named flags
- Q: Batch Error Handling → A: Support both via --fail-fast flag (default: continue)
- Q: Output Log Format → A: Plain text + Optional JSON via flag
- Q: Multi-Object Repair Behavior → A: Repair all objects individually
- Q: Preservation of Invalid Metadata → A: Strip by default, user-configurable via --keep-metadata
- Q: Multiple Input Precedence → A: Raise error if both positional and --input are provided
- Q: Repair Engine Verbosity → A: Progress bars by default, user-configurable via --verbose or --quiet
- Q: Output Filename Pattern → A: Change extension by default, user-configurable via --output-pattern
- Q: Voxel Resolution Control → A: Dynamic by default, user-configurable via --resolution

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Single File Conversion with Repair (Priority: P1)

As a 3D printing enthusiast, I want to convert a potentially broken STL file to a clean 3MF file so that it is ready for high-quality printing.

**Why this priority**: Core functionality of the application.

**Independent Test**: Convert a single non-manifold STL file and verify the resulting 3MF is manifold and viewable in standard slicers.

**Acceptance Scenarios**:

1. **Given** a non-manifold STL file, **When** I run `stl23mf input.stl` or `stl23mf --input input.stl`, **Then** a repaired `input.3mf` is created in the same directory.
2. **Given** a valid STL file and an output folder, **When** I run `stl23mf input.stl --output-folder ./output/`, **Then** a 3MF file is created in the specified folder.
3. **Given** a target 3MF file already exists, **When** I run conversion without `--overwrite`, **Then** an error is displayed and the file is not modified.
4. **Given** a target 3MF file already exists, **When** I run conversion with `--overwrite`, **Then** the file is replaced with the new conversion.

---

### User Story 2 - Bulk Recursive Processing (Priority: P2)

As a production manager, I want to process entire folders of STL files recursively so that I can automate my workflow for large projects.

**Why this priority**: Enables automation and handles large datasets as requested.

**Independent Test**: Run the command on a nested directory structure and verify that all STL files are converted and placed in the expected locations.

**Acceptance Scenarios**:

1. **Given** a directory with nested folders containing STL files, **When** I run `stl23mf --recursive input_dir/` or `stl23mf --recursive --input input_dir/`, **Then** every STL file in the tree is converted to 3MF and placed alongside the source files.
2. **Given** an output directory is specified with `--output-folder`, **When** I run recursive conversion, **Then** the source directory structure is mirrored within the target output folder.

---

### User Story 3 - High-Performance & Low-Resource Operation (Priority: P3)

As a technical user with varied hardware, I want the tool to utilize all my CPU cores for speed or limit memory usage for stability on small devices.

**Why this priority**: Directly addresses the performance and portability constraints.

**Independent Test**: Run conversion on a 2GB+ STL file on a low-memory device (e.g., Raspberry Pi) and verify completion without OOM.

**Acceptance Scenarios**:

1. **Given** a multi-core system, **When** I run conversion with `--parallel`, **Then** CPU utilization scales across available cores.
2. **Given** a low-memory environment, **When** I use `--low-memory`, **Then** peak memory usage remains below 512MB even for large files.

### Edge Cases

- **Corrupted STL**: Handling files that are not valid STL (binary or ASCII).
- **Zero-Byte Files**: Graceful error handling for empty files.
- **Circular References/Deep Nesting**: Limits on recursive depth to prevent stack overflow or filesystem issues.
- **Mesh Repair Failures**: What happens if a mesh is "unrepairable" by the current algorithm?

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The system MUST convert STL (ASCII and Binary) to 3MF format and MUST support 3MF-to-3MF processing for repair purposes.
- **FR-002**: The system MUST detect mesh issues (non-manifold edges, holes, self-intersections) in both STL and 3MF inputs.
- **FR-003**: The system MUST fix detected mesh issues to ensure the output is a valid "watertight" mesh, preserving 3MF-specific attributes during the process.
- **FR-004**: The system MUST support recursive folder traversal for bulk processing of both .stl and .3mf files.
- **FR-005**: The system MUST implement parallel processing of multiple files by default.
- **FR-006**: The system MUST provide a "low-memory" mode that prioritizes stability over speed for large files.
- **FR-007**: The system MUST be cross-platform (Windows, Linux, macOS).
- **FR-008**: The mesh repair logic MUST match or exceed the repair quality formerly provided by Microsoft 3DBuilder. The system MUST employ a Hybrid Approach: attempt topological repair (fixing non-manifold edges and holes while preserving detail) as the primary method, falling back to robust voxel-based remeshing only for extremely broken meshes that cannot be repaired topologically.
- **FR-009**: The system MUST produce 3MF files that are fully compliant with the ISO/ASTM 52915 standard.
- **FR-010**: The system MUST support an optional `--output-folder` flag to redirect converted files, defaulting to the source directory if omitted.
- **FR-011**: The system MUST NOT overwrite existing files by default and MUST provide a clear error message if a collision occurs.
- **FR-012**: The system MUST provide an `--overwrite` flag to allow replacing existing target files.
- **FR-013**: The system MUST support multi-part (multi-object) 3MF files, repairing all objects individually while preserving the object hierarchy and spatial relationships.
- **FR-014**: The system MUST preserve color information (vertex colors, face colors, or materials) when repairing 3MF files.
- **FR-015**: The system MUST preserve additional media components (e.g., textures/pictures) and slicer settings (metadata/config) embedded within 3MF files.
- **FR-016**: The system MUST support both positional arguments and the `--input` flag for specifying input files or directories.
- **FR-017**: The system MUST continue processing other files in batch mode if one fails, unless the `--fail-fast` flag is specified. Failed files MUST be logged.
- **FR-018**: The system MUST support a `--log-format json` flag to provide machine-readable output for all operations, in addition to standard human-readable text output.
- **FR-019**: The system MUST strip invalid or corrupt metadata by default during repair, but MUST provide a `--keep-metadata` flag to attempt preservation of all metadata.
- **FR-020**: The system MUST provide progress bars for long-running operations by default, but MUST support `--verbose` (full fix details) and `--quiet` (errors only) flags to control output verbosity.
- **FR-021**: The system MUST use the input basename with the `.3mf` extension for output by default, but MUST support an `--output-pattern` flag to allow custom naming (e.g., `{name}_repaired`).
- **FR-022**: The system MUST preserve the source directory structure within the target output folder by default, but MUST support a `--flatten` flag to place all output files in the root of the output folder.

### Key Entities *(include if feature involves data)*

- **Mesh**: The geometric representation containing vertices, edges, and facets.
- **STL File**: Triangulated surface input format.
- **3MF File**: The primary input/output format (XML-based, supports metadata, units, materials, and textures).
- **Repair Engine**: The core component responsible for topological analysis and correction.
- **Media Assets**: Embedded non-geometric data like PNG/JPG textures.
- **Metadata**: Slicer settings and project information stored within the 3MF package.
- **Multi-Object Assembly**: The structural representation of multiple parts within a single 3MF project.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100% of converted/repaired 3MF files pass "manifoldness" checks in industry-standard tools (e.g., Netfabb, PrusaSlicer).
- **SC-002**: Processing of a 1GB file completes in under 5 minutes on a modern 8-core CPU.
- **SC-003**: The application runs successfully on a Raspberry Pi 4 with 2GB RAM using `--low-memory` for files up to 500MB.
- **SC-004**: Zero data loss (original geometry, colors, textures, and slicer settings preserved) during conversion/repair of valid meshes.
- **SC-005**: 100% of generated/repaired 3MF files pass the official 3MF Consortium validator for ISO/ASTM 52915 compliance.

## Assumptions

- **A-001**: "Microsoft 3DBuilder quality" refers primarily to the ability to fix non-manifold geometry and fill complex holes without distorting the overall shape.
- **A-002**: Recursive output will follow a "parallel tree" approach when `--output-folder` is used, mirroring the input structure in the target directory.
- **A-003**: Large files will be handled via streaming or memory-mapped files to avoid loading the entire mesh into RAM when constrained.
- **A-004**: The system will use standard CLI exit codes (0 for success, non-zero for errors).
it codes (0 for success, non-zero for errors).
