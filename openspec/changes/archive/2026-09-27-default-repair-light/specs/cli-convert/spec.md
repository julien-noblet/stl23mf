# Spec Delta: cli-convert

## MODIFIED Requirements

### Requirement: Command-line file conversion
The CLI tool SHALL accept an input file argument and an output file argument (or deduce the output name by replacing extension with `.3mf`), convert the model, and write the 3MF archive. By default, the CLI SHALL apply light mesh repair unless `--repair none` is specified.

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

#### Scenario: Input file not found
- **WHEN** the user specifies a non-existent input file path
- **THEN** the CLI outputs a descriptive error message to stderr and terminates with a non-zero exit code
