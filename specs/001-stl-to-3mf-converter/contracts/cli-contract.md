# CLI Contract: stl23mf

The `stl23mf` tool is a Command Line Interface for converting and repairing 3D meshes.

## Command Syntax

```bash
stl23mf [INPUT_PATH] [FLAGS]
```

### Arguments

- `INPUT_PATH`: Path to an STL or 3MF file, or a directory. (Positional, or via `--input`).

### Flags

| Flag | Description | Default |
| :--- | :--- | :--- |
| `--input, -i <PATH>` | Explicit input path (file or directory). | N/A |
| `--output-folder, -o <PATH>` | Target directory for converted files. | Input directory |
| `--recursive, -r` | Process folders recursively. | false |
| `--parallel, -p` | Process multiple files in parallel. | true |
| `--threads <NUM>` | Number of threads to use. | MAX_CPU |
| `--low-memory` | Use memory-efficient algorithms (slower). | false |
| `--overwrite` | Overwrite existing output files. | false |
| `--fail-fast` | Stop batch processing on first error. | false |
| `--log-format <fmt>` | Output format: `text` or `json`. | `text` |
| `--keep-metadata` | Attempt to preserve invalid 3MF metadata. | false |
| `--version, -v` | Print version information. | N/A |
| `--help, -h` | Print help information. | N/A |

## Exit Codes

| Code | Meaning |
| :--- | :--- |
| `0` | Success (all files processed). |
| `1` | Partial Failure (some files failed in batch mode). |
| `2` | Critical Error (invalid arguments, I/O error, crash). |
| `3` | Specification Violation (output failed ISO/ASTM 52915 validation). |

## JSON Log Schema (`--log-format json`)

```json
{
  "timestamp": "ISO-8601",
  "level": "INFO|WARN|ERROR",
  "event": "processing_started|file_converted|repair_applied|error",
  "file": "/path/to/file",
  "details": {
    "original_format": "STL|3MF",
    "repair_tier": 0|1|2,
    "issue_count": 5,
    "duration_ms": 120,
    "error_message": "String (if applicable)"
  }
}
```
