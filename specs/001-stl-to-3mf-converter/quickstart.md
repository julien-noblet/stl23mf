# Quickstart: stl23mf

## Installation

### From Binary (Recommended)
Download the latest release for your platform and add it to your PATH.

### From Source (Requires Rust 1.75+)
```bash
git clone https://github.com/user/stl23mf
cd stl23mf
cargo install --path .
```

## Basic Usage

### Convert a single file
```bash
stl23mf model.stl
```
Outputs `model.3mf` in the same directory.

### Batch process a folder recursively
```bash
stl23mf ./parts -r -o ./output
```

### Repair a broken mesh (Paranoid Mode)
```bash
stl23mf broken.stl --paranoid
```

### Low-memory mode (e.g., Raspberry Pi)
```bash
stl23mf large_file.stl --low-memory
```

## Troubleshooting
- **Mesh still not manifold**: Try `--paranoid` to force voxel remeshing.
- **Out of Memory**: Use `--low-memory` and reduce `--threads`.
- **Permission Denied**: Ensure you have write access to the output folder.
