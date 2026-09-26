# Tasks: 3MF Archive Reader and Importer

## 1. 3MF Archive Unpacking & Model Location

- [x] 1.1 Implement archive inspection in `src/io/threemf.rs` to locate the 3D model XML file via `_rels/.rels` target or fallback `3D/3dmodel.model` — verify with unit tests inspecting synthetic ZIP archives.
- [x] 1.2 Handle invalid or corrupted zip archives with explicit error reporting — verify with unit tests on corrupt buffers.

## 2. 3MF Model XML Parsing

- [x] 2.1 Implement streaming XML parser in `src/io/threemf.rs` using `quick-xml` to extract `<vertex>` and `<triangle>` elements into `Mesh` — verify with unit tests parsing model XML data.
- [x] 2.2 Support multi-object definitions merged into a single `Mesh` with offset vertex indices — verify with unit tests on multi-object model XML.

## 3. CLI Input Routing & Integration Verification

- [x] 3.1 Update CLI in `src/main.rs` to auto-detect input file format (STL vs 3MF) by extension and magic bytes — verify with CLI run tests.
- [x] 3.2 Integration verification: execute round-trip conversion reading a `.3mf` model, verifying vertex/face count preservation, and writing output — verify with integration test in `tests/integration_3mf_read.rs`.
