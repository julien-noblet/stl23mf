# cli-convert Specification

## Purpose

Provides a command-line interface for converting input 3D mesh files into output 3MF files.

## Requirements

### Requirement: Command-line file conversion
The CLI tool SHALL accept an input file argument and an output file argument (or deduce the output name by replacing extension with `.3mf`), convert the model, and write the 3MF archive. By default, the CLI SHALL apply light mesh repair unless `--repair` is explicitly specified. The `--repair` argument SHALL accept `none`, `light`, `medium`, `max`, `extra`, or `ultra`.

#### Scenario: Basic conversion invocation
- **WHEN** the user executes `stl23mf input.stl -o output.3mf` without specifying `--repair`
- **THEN** the application reads `input.stl`, applies light mesh repair by default, logs the repair report, and writes `output.3mf` with exit code 0

#### Scenario: Disabling repair
- **WHEN** the user executes `stl23mf input.stl -o output.3mf --repair none`
- **THEN** the application converts the model without modifying vertices or faces

#### Scenario: 3MF input conversion invocation
- **WHEN** the user executes `stl23mf model.3mf -o repaired.3mf`
- **THEN** the application reads `model.3mf`, loads the mesh geometry, and writes `repaired.3mf` with exit code 0

#### Scenario: Conversion with repair flags
- **WHEN** the user runs `stl23mf model.stl -o repaired.3mf --repair light`
- **THEN** the application runs the specified repair pipeline, logs the repair metrics, and outputs the repaired 3MF model

#### Scenario: Conversion with repair medium flag
- **WHEN** the user runs `stl23mf model.stl -o repaired.3mf --repair medium`
- **THEN** the application executes the medium repair pipeline (including orphan pruning and seam splitting) and writes the repaired model without decimation

#### Scenario: Conversion with repair max flag
- **WHEN** the user runs `stl23mf model.stl -o repaired.3mf --repair max`
- **THEN** the application executes the max repair pipeline and writes the repaired model

#### Scenario: Conversion with repair extra flag
- **WHEN** the user runs `stl23mf model.stl -o repaired.3mf --repair extra`
- **THEN** the application executes the extra repair pipeline (including boundary edge stitching and open-shell pruning) and writes the repaired model

#### Scenario: Conversion with repair ultra flag
- **WHEN** the user runs `stl23mf model.stl -o repaired.3mf --repair ultra`
- **THEN** the application executes the ultra volumetric repair pipeline (pre-simplification, SDF voxelization, and dual contouring) and outputs a watertight manifold model

#### Scenario: Input file not found
- **WHEN** the user specifies a non-existent input file path
- **THEN** the CLI outputs a descriptive error message to stderr and terminates with a non-zero exit code

### Requirement: Mesh Simplification CLI Options
The CLI tool SHALL accept an optional `--simplify` argument (taking an optional preset value defaulting to `extra-high`, with valid choices: `extra-high`, `high`, `medium`, `low`, `extra-low`) and an optional `--decimate` argument (taking an integer or float percentage between 0 and 100) to explicitly request QEM mesh simplification during conversion. If `--simplify` is provided without any argument, it SHALL automatically default to `extra-high`.
The CLI tool SHALL accept an optional `--simplify-planar` flag to enable coplanar face decimation without edge collapse on feature boundaries.
The CLI tool SHALL accept an optional `--planar-angle` argument (taking a float in degrees, defaulting to `0.5`) specifying the maximum normal angular deviation for triangles to be clustered into the same planar region.

#### Scenario: Simplification flag with default preset
- **WHEN** the user executes `stl23mf model.stl --simplify`
- **THEN** the application simplifies the mesh using the `extra-high` preset and writes the output

#### Scenario: Simplification flag with explicit preset
- **WHEN** the user executes `stl23mf model.stl --simplify high`
- **THEN** the application simplifies the mesh using the `high` preset tolerance

#### Scenario: Decimation percentage flag
- **WHEN** the user executes `stl23mf model.stl --decimate 40`
- **THEN** the application simplifies the mesh targeting a 40% reduction in triangle count

#### Scenario: Planar simplification flag with default angle
- **WHEN** the user executes `stl23mf model.stl --simplify-planar`
- **THEN** the application performs coplanar face decimation using a default angular tolerance of 0.5 degrees, keeping boundary edges and feature silhouettes intact

#### Scenario: Planar simplification with custom angle tolerance
- **WHEN** the user executes `stl23mf model.stl --simplify-planar --planar-angle 1.0`
- **THEN** the application clusters coplanar triangles with normal deviations up to 1.0 degree and decimates interior coplanar vertices

### Requirement: Orphan Island Face Threshold Option
The CLI tool SHALL accept an optional `--min-island-faces` argument (defaulting to 4) specifying the maximum number of connected faces for a component to be classified as an orphan island and removed during medium and max repair.

#### Scenario: Custom island threshold passed
- **WHEN** the user executes `stl23mf model.stl --repair medium --min-island-faces 8`
- **THEN** any disconnected component containing 8 or fewer faces is purged during repair

### Requirement: Directory batch processing
When the input argument is a directory, the CLI SHALL enter batch processing mode, recursively scanning all entries without following symbolic links. For each STL or 3MF file found, it SHALL convert and repair the mesh and write a `.3mf` file. Unhandled files SHALL be copied to the destination preserving relative subdirectories if an output directory is specified, or left untouched if no output directory is specified. If a target file already exists, the application SHALL prompt the user for confirmation unless `--force` (or `-f`) is specified. Upon completion, the application SHALL print a summary table detailing processed files, sizes, actions, and repair statistics.

#### Scenario: Batch processing with output directory
- **WHEN** the user executes `stl23mf ./input_dir -o ./output_dir`
- **THEN** the application recreates subdirectories in `./output_dir`, converts and repairs all `.stl` and `.3mf` files into `.3mf` in `./output_dir`, copies non-3D files into `./output_dir` preserving relative hierarchy, displays a summary table, and exits with code 0

#### Scenario: Batch processing in-place without output directory
- **WHEN** the user executes `stl23mf ./input_dir` without `-o`
- **THEN** the application converts each `.stl` file to a corresponding `.3mf` file in the same directory, repairs `.3mf` files (prompting before overwrite unless `--force` is used), leaves unhandled files untouched, and displays a summary table

#### Scenario: Overwrite protection with force flag
- **WHEN** the user executes `stl23mf ./input_dir -o ./output_dir --force` and target files already exist in `./output_dir`
- **THEN** the application overwrites existing target files without prompting the user for confirmation

#### Scenario: Symlink skipping
- **WHEN** the input directory contains symbolic links to files or subdirectories
- **THEN** the application skips the symbolic links without following them, preventing infinite recursion loops

#### Scenario: Fault-tolerant execution on invalid files
- **WHEN** one or more 3D files in the input directory cannot be parsed or are corrupted
- **THEN** the application records the failure in the summary table, proceeds to process the remaining files, and prints the summary with the failure details

### Requirement: Interactive Manifold Repair Escalation and Automation Flags
The CLI SHALL assess whether the mesh is a watertight 2-manifold after the initial repair pass. If the mesh is not manifold, the CLI SHALL propose to escalate the repair level progressively (`none` -> `light` -> `medium` -> `max` -> `extra`) in interactive mode. When the `extra` level is reached and the mesh remains non-manifold, the CLI SHALL propose to apply mesh simplification (`--simplify` with default `extra-high` preset).
Because the `ultra` volumetric reconstruction pipeline is inherently destructive to original topology and surface facets, the CLI SHALL NEVER automatically escalate to `ultra` and SHALL NEVER propose `ultra` during interactive prompts.
The CLI SHALL accept an `--auto-heal` flag to automatically escalate through repair tiers (`light` -> `medium` -> `max` -> `extra` -> `simplify`) without prompting until the mesh is manifold or those tiers are exhausted. `--auto-heal` SHALL NOT escalate to `ultra`.
The CLI SHALL accept a `--non-interactive` flag to suppress all prompts and retain the user-specified repair level without escalating.
In batch mode, interactive escalation SHALL be prompted for each non-manifold file encountered unless `--auto-heal` or `--non-interactive` is provided.

During interactive escalation and `--auto-heal`, the CLI SHALL track the best candidate mesh across all attempted tiers according to topological health (watertight manifold prioritized, followed by lowest penalty score `(non_manifold_edges * 2) + open_edges`, with lower repair levels preferred on ties). If a subsequent repair tier produces a worse topological result than an earlier tier, the CLI SHALL rollback to the best candidate mesh and notify the user. When candidate rollback messages are logged, penalty scores for disqualified empty meshes SHALL be displayed as `disqualified` rather than raw integer values (`18446744073709551615`).
If the input mesh contains zero triangles (`triangles == 0`), the CLI SHALL bypass repair escalation and `--auto-heal` loops completely.

#### Scenario: Interactive escalation accepted by user
- **WHEN** the user runs `stl23mf model.stl` without flags and the model has open boundary edges after light repair in an interactive terminal
- **THEN** the CLI prompts the user to escalate to `medium`, applies incremental medium repairs upon affirmative response, and re-checks manifold status

#### Scenario: Interactive escalation to extra and simplify
- **WHEN** a mesh remains non-manifold after extra repair in interactive mode
- **THEN** the CLI prompts the user to attempt mesh simplification (`--simplify`), and does not prompt to escalate to `ultra`

#### Scenario: Interactive escalation declined by user
- **WHEN** the user declines a repair escalation prompt
- **THEN** the CLI stops escalating, retains the current mesh, displays the final status, and writes the output file

#### Scenario: Auto-heal flag execution without ultra escalation
- **WHEN** the user executes `stl23mf model.stl --auto-heal` on a severely broken non-manifold mesh
- **THEN** the CLI automatically escalates through repair levels (`light` -> `medium` -> `max` -> `extra` -> `simplify`) and halts when non-manifold without executing `ultra`

#### Scenario: Non-interactive flag execution
- **WHEN** the user executes `stl23mf model.stl --non-interactive` on a non-manifold mesh
- **THEN** the CLI performs only the requested repair tier, prompts no questions, displays the final state, and writes the output file

#### Scenario: Escalation rolls back when higher tier degrades mesh
- **WHEN** repair escalation proceeds to `extra` or `simplify` and produces a higher defect score than `max`
- **THEN** the CLI automatically rolls back to the `max` candidate mesh, informs the user of the rollback, and writes the `max` result

#### Scenario: Empty mesh bypasses repair escalation
- **WHEN** a mesh with 0 triangles is processed with `--auto-heal` or in interactive mode
- **THEN** the CLI skips the escalation loop and reports non-manifold status without iterating through repair levels

#### Scenario: Rollback displays clean penalty formatting
- **WHEN** a repair tier degrades a mesh or produces a disqualified state during escalation
- **THEN** the CLI formats any infinite or disqualified penalty score as `disqualified` rather than printing raw maximum unsigned integer values

### Requirement: Execution Verbosity and Progress Tracing
The CLI SHALL support cumulative `-v` flags (`-v`, `-vv`, `-vvv`) to control the verbosity of real-time progress logging and final diagnostic depth. Level 0 (no `-v`) outputs standard summary milestones. Level 1 (`-v`) outputs live progress for major repair stages and comprehensive final geometric diagnostics. Level 2 (`-vv`) outputs algorithmic metrics (hole sizes, component counts, pass timings in milliseconds). Level 3 (`-vvv`) outputs deep debug traces including edge indices and quadric collapse metrics.

#### Scenario: Single verbose flag logs major stages
- **WHEN** the user executes `stl23mf model.stl -v`
- **THEN** the CLI logs live messages as each repair stage (welding, degenerate removal, capping, normal alignment) begins and completes

#### Scenario: Double verbose flag logs algorithmic metrics
- **WHEN** the user executes `stl23mf model.stl -vv`
- **THEN** the CLI outputs detailed metrics per pass, including boundary loop lengths, island face counts, and execution durations

### Requirement: Final Mesh Topological State Reporting
Upon completing processing for a mesh file, the CLI SHALL output a final status message summarizing whether the generated mesh is a watertight 2-manifold or detailing residual defects (count of open boundary edges and count of non-manifold edges of degree >= 3).

#### Scenario: Watertight manifold status report
- **WHEN** the final mesh has no boundary or non-manifold edges
- **THEN** the CLI prints a status confirmation indicating that the mesh is a watertight 2-manifold

#### Scenario: Non-manifold defect status report
- **WHEN** the final mesh contains residual defects after all applied repair passes
- **THEN** the CLI prints a status warning detailing the exact number of open boundary edges and non-manifold edges

### Requirement: Thumbnail CLI Flags and Interactive Management
The CLI SHALL accept a `--preview` flag to preview the thumbnail, a `--regenerate-thumbnail` flag to force regeneration when an existing thumbnail is present, and a `--no-thumbnail` flag to disable thumbnail creation.
In interactive mode:
- If the source file has no thumbnail (e.g., STL file), the CLI SHALL prompt the user whether to generate a 3MF thumbnail (`[Y/n]`).
- If the source file already contains a thumbnail (e.g., 3MF file), the CLI SHALL prompt the user whether to regenerate it (`[y/N]`, preserving the existing thumbnail by default).
In non-interactive mode (`--non-interactive` or `--auto-heal`):
- For source files with an existing thumbnail, the CLI SHALL preserve the existing thumbnail by default unless `--regenerate-thumbnail` is specified.
- For source files without a thumbnail, the CLI SHALL generate a new thumbnail by default unless `--no-thumbnail` is specified.

#### Scenario: Interactive prompt for STL source accepted
- **WHEN** converting an STL file in interactive mode without `--no-thumbnail`
- **THEN** the CLI prompts `Generate 3MF preview thumbnail? [Y/n]` and generates an isometric thumbnail upon affirmative response

#### Scenario: Interactive prompt for 3MF source with existing thumbnail
- **WHEN** converting a 3MF file with an existing thumbnail in interactive mode without `--regenerate-thumbnail`
- **THEN** the CLI prompts whether to regenerate the thumbnail (`[y/N]`), preserving the original thumbnail upon negative or default response

#### Scenario: Non-interactive conversion preserves existing thumbnail by default
- **WHEN** running in non-interactive mode on a 3MF file containing an existing thumbnail
- **THEN** the CLI retains the existing thumbnail in the output 3MF without prompting

#### Scenario: Non-interactive conversion with regenerate flag
- **WHEN** running with `--regenerate-thumbnail` on a 3MF file containing an existing thumbnail
- **THEN** the CLI generates a new isometric thumbnail and replaces the original image in the output

#### Scenario: Preview flag displays image
- **WHEN** running with `--preview`
- **THEN** the CLI displays the resulting thumbnail image via terminal graphics or launches the system default viewer

### Requirement: Progress Bar Indicators
The CLI SHALL accept an optional `--progress` flag, with `--progression` supported as a visible alias, to display real-time terminal progress bars during conversion. By default (without `--progress` or `--progression`), progress bars SHALL NOT be shown.

In single-file conversion mode with progress enabled, the CLI SHALL display a dynamic progress bar detailing the current stage (reading input, mesh repair, simplification, thumbnail generation, writing 3MF), showing elapsed time, estimated time of arrival (ETA), current stage name, and completion percentage. Repair and simplification summary metrics (initial vs final triangle counts, welded vertices, simplified triangles) SHALL remain accessible and logged to the terminal even when progress bars are enabled.

In directory batch conversion mode with progress enabled, the CLI SHALL display two stacked progress bars:
1. An overall batch progress bar displaying completed file count, total files, percentage, elapsed time, ETA, and processing rate (files per second).
2. An active task progress bar displaying the current stage of the active file being processed.

When an interactive prompt is required (such as overwrite confirmation, repair escalation prompt, or thumbnail prompt), the CLI SHALL suspend the active progress bars so the prompt is displayed cleanly, and resume the progress bars after user response.

When standard output is not a terminal (e.g., redirected to a pipe or file), the CLI SHALL suppress progress bar rendering to avoid emitting control sequences into the output stream.

#### Scenario: Progress flag enabled in single file conversion
- **WHEN** the user executes `stl23mf model.stl -o model.3mf --progress`
- **THEN** the CLI renders an interactive progress bar showing current processing stages with elapsed time, ETA, and percentage, finishing upon completion

#### Scenario: Progression alias flag accepted
- **WHEN** the user executes `stl23mf model.stl -o model.3mf --progression`
- **THEN** the CLI enables the progress bar indicators identically to `--progress`

#### Scenario: Progress disabled by default
- **WHEN** the user executes `stl23mf model.stl -o model.3mf` without `--progress` or `--progression`
- **THEN** the CLI does not render terminal progress bars

#### Scenario: Batch directory conversion with multi-progress bars
- **WHEN** the user executes `stl23mf ./input_dir -o ./output_dir --progress`
- **THEN** the CLI displays a global directory progress bar tracking total file count, rate, and ETA, alongside an active task bar tracking the current file's stage

#### Scenario: Interactive prompt suspends progress bar
- **WHEN** conversion requires interactive user input (e.g. repair escalation or overwrite prompt) while `--progress` is enabled
- **THEN** the CLI temporarily clears or suspends the progress bars, displays the prompt on a clean line, and resumes progress display after user input

#### Scenario: Non-TTY redirection suppresses progress bars
- **WHEN** the user executes `stl23mf model.stl --progress > output.log` in a non-interactive shell where stdout is not a TTY
- **THEN** no terminal progress bar escape sequences are emitted to the redirected output

#### Scenario: Simplification report visible with progress enabled
- **WHEN** the user executes `stl23mf model.stl --simplify-planar --progress`
- **THEN** progress bars are rendered and the simplification summary details (including simplified triangle count) are printed without corrupting the progress line
