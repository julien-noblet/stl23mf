# Spec Delta

## MODIFIED Requirements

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
