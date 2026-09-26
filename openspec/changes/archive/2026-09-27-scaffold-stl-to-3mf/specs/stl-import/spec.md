# Spec Delta: stl-import

## Purpose

Provides parsing capabilities for 3D triangle meshes stored in binary and ASCII STL file formats into an in-memory mesh representation.

## ADDED Requirements

### Requirement: Binary STL Parsing
The system SHALL parse standard binary STL files containing a 80-byte header, 32-bit triangle count, and sequence of 50-byte facet records (normal vector, 3 vertices, and 2-byte attribute byte count).

#### Scenario: Valid binary STL file is parsed
- **WHEN** a valid binary STL file path is provided to the importer
- **THEN** the system returns a triangle mesh structure with the expected number of vertices and faces

#### Scenario: Truncated binary STL file
- **WHEN** a binary STL file has fewer bytes than indicated by the facet count header
- **THEN** the importer returns an explicit error describing the unexpected end of file

### Requirement: ASCII STL Parsing
The system SHALL parse standard ASCII STL files starting with `solid` and containing `facet normal` and `outer loop` blocks.

#### Scenario: Valid ASCII STL file is parsed
- **WHEN** a valid ASCII STL file path is provided to the importer
- **THEN** the system parses the facets and constructs a valid triangle mesh

#### Scenario: Auto-detection between ASCII and binary
- **WHEN** an STL file is provided without explicit format hint
- **THEN** the importer automatically detects whether the file is binary or ASCII and applies the correct parsing logic
