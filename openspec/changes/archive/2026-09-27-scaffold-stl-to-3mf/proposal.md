# Proposal: Scaffold STL to 3MF Conversion Pipeline

## Why

3D printing workflows frequently rely on the legacy STL format, which lacks modern metadata, connectivity, and compression. Modern slicing software and printers prefer the 3MF format. This initial change establishes the foundational Rust workspace, core mesh data structures, and an end-to-end Level 0 (raw) conversion pipeline from STL to 3MF.

## What Changes

- Initialize a Cargo binary and library workspace for `stl23mf`.
- Implement an in-memory mesh representation capable of holding indexed vertices and triangular faces.
- Implement an STL reader supporting both binary and ASCII STL formats.
- Implement a 3MF packager generating valid Open Packaging Conventions (OPC) zip archives containing `[Content_Types].xml`, `_rels/.rels`, and `3D/3dmodel.model`.
- Provide a CLI entrypoint supporting input and output file arguments (`stl23mf <INPUT> -o <OUTPUT>`).

## Capabilities

### New Capabilities
- `stl-import`: Parse binary and ASCII STL files into an in-memory triangle mesh.
- `threemf-export`: Package triangle mesh data into a compliant 3MF file archive.
- `cli-convert`: CLI interface to run the conversion pipeline from the command line.

### Modified Capabilities
<!-- None: This is a greenfield project with no preexisting specs. -->

## Impact

- Adds `Cargo.toml` and Rust source files under `src/`.
- Introduces core dependencies: `clap` (CLI), `byteorder` (binary STL), `zip` and `quick-xml` (3MF packaging).
