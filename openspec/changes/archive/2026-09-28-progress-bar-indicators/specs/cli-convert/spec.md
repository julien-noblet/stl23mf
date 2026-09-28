# Spec Delta

## ADDED Requirements

### Requirement: Progress Bar Indicators
The CLI SHALL accept an optional `--progress` flag, with `--progression` supported as a visible alias, to display real-time terminal progress bars during conversion. By default (without `--progress` or `--progression`), progress bars SHALL NOT be shown.

In single-file conversion mode with progress enabled, the CLI SHALL display a dynamic progress bar detailing the current stage (reading input, mesh repair, simplification, thumbnail generation, writing 3MF), showing elapsed time, estimated time of arrival (ETA), current stage name, and completion percentage.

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
