# Spec Delta: cli-convert

## MODIFIED Requirements

### Requirement: Command-line file conversion
The CLI tool SHALL accept an input file argument and an output file argument (or deduce the output name by replacing extension with `.3mf`), convert the model, and write the 3MF archive.

#### Scenario: Basic conversion invocation
- **WHEN** the user executes `stl23mf input.stl -o output.3mf`
- **THEN** the application reads `input.stl`, converts its geometry, and writes `output.3mf` with exit code 0

#### Scenario: 3MF input conversion invocation
- **WHEN** the user executes `stl23mf model.3mf -o repaired.3mf`
- **THEN** the application reads `model.3mf`, loads the mesh geometry, and writes `repaired.3mf` with exit code 0

#### Scenario: Input file not found
- **WHEN** the user specifies a non-existent input file path
- **THEN** the CLI outputs a descriptive error message to stderr and terminates with a non-zero exit code
