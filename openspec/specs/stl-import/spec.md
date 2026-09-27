# stl-import Specification

## Purpose

Provides parsing capabilities for 3D triangle meshes stored in binary and ASCII STL file formats into an in-memory mesh representation.

## Requirements

### Requirement: Binary STL Parsing
The system SHALL parse standard binary STL files containing an 80-byte header, 32-bit triangle count, and sequence of 50-byte facet records (normal vector, 3 vertices, and 2-byte attribute byte count). For performance on multi-core systems, the parsing of facet records SHALL be executed concurrently using data parallelism across chunked buffer segments while preserving deterministic vertex and face order identical to sequential parsing.

#### Scenario: Valid binary STL file is parsed
- **WHEN** a valid binary STL file path is provided to the importer
- **THEN** the system parses facet records using parallel chunks and returns a triangle mesh structure with the expected number of vertices and faces matching deterministic sequential ordering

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
