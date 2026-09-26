# Design: 3MF Archive Reader and Importer

## Context

The codebase supports reading STL files and writing 3MF archives. To allow repairing and converting existing 3MF files, we need an inbound 3MF reader that extracts geometry into the shared `Mesh` structure.

## Goals / Non-Goals

**Goals:**
- Unpack 3MF ZIP containers using `zip::ZipArchive`.
- Locate the main model XML part using `_rels/.rels` target or falling back to `3D/3dmodel.model`.
- Parse `<vertex>` and `<triangle>` tags using `quick-xml` event-based parsing for high performance and low memory overhead.
- Support single and multi-object meshes merged into `Mesh`.
- Extend the CLI input pipeline to detect and route `.3mf` files automatically.

**Non-Goals:**
- 3MF materials, colors, textures, and component references.
- Affine coordinate transformations on `<item>` elements (identity assumed in baseline).

## Decisions

### Decision 1: Event-Driven XML Parsing via `quick-xml`
- **Rationale**: `quick-xml` allows zero-copy streaming of XML tags and attributes (`quick_xml::Reader::from_reader`). This is much faster and uses far less memory than building a full DOM tree for large meshes with millions of vertices and triangles.
- **Alternative considered**: Loading a full DOM tree with `roxmltree` (rejected: unnecessary memory allocation).

### Decision 2: Model Location Strategy
- **Design**:
  1. Attempt to open `_rels/.rels` and parse the relationship whose `Type` matches `http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel`.
  2. If `_rels/.rels` is absent or does not specify the target, default to the standard path `3D/3dmodel.model`.
- **Rationale**: Strict compliance with 3MF Core Specification while maintaining resilience against informally packaged 3MF archives.

### Decision 3: CLI Input Format Routing
- **Design**:
  1. Check file extension (`.stl` -> STL, `.3mf` -> 3MF).
  2. If extension is missing or uninformative, inspect the file's first 4 bytes (`b"PK\x03\x04"` indicates a ZIP archive, thus 3MF).
- **Rationale**: Provides a seamless user experience whether file extensions are standard or omitted.

## Risks / Trade-offs

- [Multi-object ID references] → When multiple objects are present, vertex indices must be offset appropriately when combined into a single unified `Mesh`.
