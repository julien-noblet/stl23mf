# CLI Contract: stl23mf

## Binary Name: `stl23mf`

## Usage
`stl23mf [INPUT] [FLAGS] [OPTIONS]`

## Arguments
- `[INPUT]`: Path to STL file or directory. If omitted, uses current directory.

## Flags
- `-r, --recursive`: Process directories recursively.
- `-p, --parallel`: Enable parallel processing (default: true).
- `-l, --low-memory`: Optimize for low-RAM devices (limits voxel grid size, uses streaming).
- `-f, --fail-fast`: Stop batch processing on first error.
- `--paranoid`: Force full voxel remeshing for extreme mesh issues.
- `--overwrite`: Overwrite existing output files.
- `-v, --verbose`: Enable detailed logging.
- `-q, --quiet`: Only log errors.
- `-h, --help`: Print help.
- `-V, --version`: Print version.

## Options
- `-o, --output-folder <PATH>`: Target folder for output. Mirrors input structure if recursive.
- `--output-pattern <STR>`: Custom naming pattern (e.g., `{name}_fixed`).
- `--threads <NUM>`: Number of parallel threads (default: MAX_CPU).
- `--resolution <VAL>`: Manual voxel resolution for repair.
- `--log-format <TYPE>`: Log output format (`text`, `json`).

## Exit Codes
- `0`: Success.
- `1`: Unexpected error.
- `2`: Invalid arguments.
- `3`: Mesh repair failed.
- `4`: I/O error.

## Example Output (JSON Log)
```json
{
  "timestamp": "2026-05-12T17:00:00Z",
  "level": "INFO",
  "event": "conversion_complete",
  "data": {
    "input": "part.stl",
    "output": "part.3mf",
    "repair_strategy": "hybrid",
    "duration_ms": 1250,
    "manifold": true
  }
}
```
