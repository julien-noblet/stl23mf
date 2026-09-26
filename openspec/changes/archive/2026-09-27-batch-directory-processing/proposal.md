# Proposal

## Why

Users often have folders containing multiple 3D models (STL and 3MF) alongside other assets (documentation, textures, slice configs, etc.). Currently, `stl23mf` only supports processing a single file at a time, requiring repetitive manual commands or external shell scripts.

Adding native batch directory processing allows users to convert and repair entire folder hierarchies in a single execution, safely handling non-3D files, avoiding destructive overwrites with an interactive confirmation / `--force` flag, and providing clear visibility through a final summary table with file size and repair metrics.

## What Changes

- **Automatic Directory Input Detection**: When `INPUT` is a directory, `stl23mf` enters batch processing mode automatically.
- **Recursive Traversal**: Recursively scans all subdirectories without following symlinks (preventing infinite cycles).
- **STL and 3MF Conversion & Repair**: Analyzes each file; converts and repairs STL and 3MF models to `.3mf` (using default `light` repair or specified `--repair`).
- **Non-3D File Handling**:
  - If `--output <DIR>` is provided: copies unhandled files into the corresponding relative path in the destination directory.
  - If `--output` is omitted: leaves unhandled files intact in place.
- **Overwrite Safety & Interactive Prompt**:
  - Adds `--force` (`-f`) CLI flag.
  - When an output file already exists, prompts the user for confirmation `[y/N]` unless `--force` is supplied.
- **Summary Table**:
  - Displays a summary table at the end of processing with columns: File path, Type, Status/Action, Size (source -> output), and Repair Details.
  - Displays aggregate totals (processed, converted/repaired, copied, ignored, errors).
- **Fault-Tolerant Batch Execution**: Errors on individual files are logged in the summary table without aborting the processing of subsequent files.

## Capabilities

### Modified Capabilities
- `cli-convert`: Extends CLI capabilities with recursive directory batch processing, output mirroring, overwrite protection (`--force`), and a formatted summary table.

## Impact

- CLI arguments in `src/main.rs`: Adds `--force` / `-f` flag; updates `input` and `output` validation when input is a directory.
- Batch processing module: Adds directory scanning, relative path mapping, file copying, and interactive confirmation prompt.
- Dependencies: May introduce lightweight crates such as `walkdir` (for safe non-symlink recursive traversal) and `comfy-table` (for clean console summary table rendering).
- Compatibility: Fully backward-compatible with existing single-file invocations.
