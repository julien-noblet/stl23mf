# Spec Delta: threemf-export

## ADDED Requirements

### Requirement: 3MF Package Thumbnail Embedding
When exporting a 3MF archive with an associated thumbnail image, the system SHALL store the image bytes at `Metadata/thumbnail.png` inside the ZIP package, register the thumbnail relationship in `_rels/.rels` pointing to `/Metadata/thumbnail.png`, and register the PNG default extension in `[Content_Types].xml`.

#### Scenario: Export with thumbnail includes metadata entry and relationships
- **WHEN** an in-memory mesh is exported to 3MF with a thumbnail provided
- **THEN** the resulting archive contains `Metadata/thumbnail.png`, `_rels/.rels` contains a Relationship with Type `http://schemas.openxmlformats.org/package/2006/relationships/metadata/thumbnail`, and `[Content_Types].xml` contains `<Default Extension="png" ContentType="image/png"/>`

#### Scenario: Export without thumbnail omits metadata entry
- **WHEN** an in-memory mesh is exported to 3MF with thumbnail generation disabled
- **THEN** the resulting archive does not contain `Metadata/thumbnail.png` and omits the thumbnail relationship from `_rels/.rels`
