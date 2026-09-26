# Spec Delta: cli-convert

## ADDED Requirements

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
