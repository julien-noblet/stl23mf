# Quickstart: stl23mf

`stl23mf` is a CLI tool for converting and repairing 3D meshes for high-quality printing.

## Basic Usage

Convert a single STL file to 3MF:
```bash
stl23mf model.stl
```
*Outputs: `model.3mf` (repaired and compliant).*

## Batch Processing

Convert all STL files in a directory recursively:
```bash
stl23mf ./my_models/ --recursive --output-folder ./repaired_models/
```

## Advanced Options

### Repair 3MF Files
Fix a broken 3MF file while preserving its metadata and materials:
```bash
stl23mf broken_assembly.3mf
```

### Resource Management
Convert a large file on a Raspberry Pi or low-memory device:
```bash
stl23mf massive_part.stl --low-memory
```

### Automation & Integration
Output JSON logs for integration with other tools:
```bash
stl23mf models/ --log-format json > conversion_log.json
```

## Troubleshooting

- **Collision Error**: Use `--overwrite` if you want to replace existing files.
- **Mesh Repair Failures**: If the hybrid engine cannot fix a mesh, it will log a `CRITICAL` error with details about the topological violation.
- **Compliance**: All outputs are validated against ISO/ASTM 52915. Use a 3MF validator to verify the output.
