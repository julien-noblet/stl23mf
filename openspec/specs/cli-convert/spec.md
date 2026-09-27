# cli-convert Specification

## Purpose

Provides a command-line interface for converting input 3D mesh files into output 3MF files.

## Requirements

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
