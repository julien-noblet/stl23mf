# Spec Delta: cli-convert

## MODIFIED Requirements

### Requirement: Command-line file conversion
The CLI tool SHALL accept an input file argument and an output file argument (or deduce the output name by replacing extension with `.3mf`), convert the model, and write the 3MF archive. By default, the CLI SHALL apply light mesh repair unless `--repair` is explicitly specified. The `--repair` argument SHALL accept `none`, `light`, `medium`, or `max`.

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

#### Scenario: Input file not found
- **WHEN** the user specifies a non-existent input file path
- **THEN** the CLI outputs a descriptive error message to stderr and terminates with a non-zero exit code

### Requirement: Mesh Simplification CLI Options
The CLI tool SHALL accept an optional `--simplify` argument (taking an optional preset value defaulting to `extra-high`, with valid choices: `extra-high`, `high`, `medium`, `low`, `extra-low`) and an optional `--decimate` argument (taking an integer or float percentage between 0 and 100) to explicitly request mesh simplification during conversion. If `--simplify` is provided without any argument, it SHALL automatically default to `extra-high`.

#### Scenario: Simplification flag with default preset
- **WHEN** the user executes `stl23mf model.stl --simplify`
- **THEN** the application simplifies the mesh using the `extra-high` preset and writes the output

#### Scenario: Simplification flag with explicit preset
- **WHEN** the user executes `stl23mf model.stl --simplify high`
- **THEN** the application simplifies the mesh using the `high` preset tolerance

#### Scenario: Decimation percentage flag
- **WHEN** the user executes `stl23mf model.stl --decimate 40`
- **THEN** the application simplifies the mesh targeting a 40% reduction in triangle count

## ADDED Requirements

### Requirement: Orphan Island Face Threshold Option
The CLI tool SHALL accept an optional `--min-island-faces` argument (defaulting to 4) specifying the maximum number of connected faces for a component to be classified as an orphan island and removed during medium and max repair.

#### Scenario: Custom island threshold passed
- **WHEN** the user executes `stl23mf model.stl --repair medium --min-island-faces 8`
- **THEN** any disconnected component containing 8 or fewer faces is purged during repair
