# Spec Delta: threemf-import

## ADDED Requirements

### Requirement: 3MF Thumbnail Extraction
The system SHALL inspect OPC package relationships and archive entries when loading a 3MF file to detect and extract any embedded thumbnail image bytes.

#### Scenario: Existing thumbnail discovered in 3MF archive
- **WHEN** a 3MF file containing an entry at `Metadata/thumbnail.png` (or defined in `_rels/.rels` with thumbnail relation type) is read
- **THEN** the system extracts the raw image bytes alongside the loaded mesh

#### Scenario: 3MF archive without thumbnail
- **WHEN** a 3MF file containing no thumbnail relationship or entry is read
- **THEN** the reader successfully loads the mesh and reports that no thumbnail is present
