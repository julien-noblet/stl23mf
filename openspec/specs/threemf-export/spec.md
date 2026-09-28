# threemf-export Specification

## Purpose

Enables packaging an in-memory 3D triangular mesh into a compliant 3MF file archive adhering to the 3D Manufacturing Format specification.

## Requirements

### Requirement: 3MF OPC Archive Generation
The system SHALL generate a valid ZIP archive conforming to the Open Packaging Conventions (OPC) containing required metadata descriptors and 3D model XML files.

#### Scenario: Essential archive entries created
- **WHEN** an in-memory mesh is exported to a 3MF file path
- **THEN** the resulting archive contains `[Content_Types].xml`, `_rels/.rels`, and `3D/3dmodel.model`

### Requirement: 3MF Model XML Structure
The system SHALL format `3D/3dmodel.model` with valid XML including `<model>`, `<resources>`, `<object>`, `<mesh>`, `<vertices>`, and `<triangles>` tags.

#### Scenario: Valid vertex and triangle export
- **WHEN** exporting a mesh with N vertices and M triangles
- **THEN** `3D/3dmodel.model` contains exactly N `<vertex>` elements with x, y, z coordinates and M `<triangle>` elements referencing 0-based vertex indices v1, v2, v3

### Requirement: 3MF Package Thumbnail Embedding
When exporting a 3MF archive with an associated thumbnail image, the system SHALL store the image bytes at `Metadata/thumbnail.png` inside the ZIP package, register the thumbnail relationship in `_rels/.rels` pointing to `/Metadata/thumbnail.png`, and register the PNG default extension in `[Content_Types].xml`.

#### Scenario: Export with thumbnail includes metadata entry and relationships
- **WHEN** an in-memory mesh is exported to 3MF with a thumbnail provided
- **THEN** the resulting archive contains `Metadata/thumbnail.png`, `_rels/.rels` contains a Relationship with Type `http://schemas.openxmlformats.org/package/2006/relationships/metadata/thumbnail`, and `[Content_Types].xml` contains `<Default Extension="png" ContentType="image/png"/>`

#### Scenario: Export without thumbnail omits metadata entry
- **WHEN** an in-memory mesh is exported to 3MF with thumbnail generation disabled
- **THEN** the resulting archive does not contain `Metadata/thumbnail.png` and omits the thumbnail relationship from `_rels/.rels`
