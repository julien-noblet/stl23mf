# Proposal: 3MF Archive Reader and Importer

## Why

To support inspecting, converting, and repairing existing 3MF files, `stl23mf` must be capable of reading 3MF archives in addition to STL files. This capability allows users to supply a `.3mf` file as input to the tool.

## What Changes

- Implement a 3MF reader in `src/io/threemf.rs` that unpacks OPC ZIP archives and parses the 3D model XML document.
- Parse `<vertices>` and `<triangles>` elements inside `<mesh>` into the in-memory `Mesh` structure.
- Handle relationship parsing via `_rels/.rels` (or fallback to standard `3D/3dmodel.model` path).
- Update the CLI entry point to accept `.3mf` input files, auto-detecting the file type by extension or content.

## Capabilities

### New Capabilities
- `threemf-import`: Parse 3MF OPC ZIP archives and deserialize 3D model XML geometry into in-memory `Mesh` representations.

### Modified Capabilities
- `cli-convert`: Support `.3mf` files as valid input sources alongside `.stl` files.

## Impact

- Adds 3MF parsing functions to `src/io/threemf.rs` using `zip` and `quick-xml`.
- Modifies `src/main.rs` to route input files based on format detection.
- Re-exports 3MF reading helpers from `src/io/mod.rs` and `src/lib.rs`.
