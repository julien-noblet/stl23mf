# stl-import Specification

## Purpose

Provides parsing capabilities for 3D triangle meshes stored in binary and ASCII STL file formats into an in-memory mesh representation.

## Requirements

### Requirement: Binary STL Parsing
The system SHALL parse standard binary STL files containing an 80-byte header, 32-bit triangle count, and sequence of 50-byte facet records (normal vector, 3 vertices, and 2-byte attribute byte count). For performance on multi-core systems, the parsing of facet records SHALL be executed concurrently using data parallelism across chunked buffer segments while preserving deterministic vertex and face order identical to sequential parsing. The parser SHALL validate that all parsed float values are finite numbers, rejecting `NaN` or `Infinity` coordinate values with an explicit error.

#### Scenario: Valid binary STL file is parsed
- **WHEN** a valid binary STL file path is provided to the importer
- **THEN** the system parses facet records using parallel chunks and returns a triangle mesh structure with the expected number of vertices and faces matching deterministic sequential ordering

#### Scenario: Truncated binary STL file
- **WHEN** a binary STL file has fewer bytes than indicated by the facet count header
- **THEN** the importer returns an explicit error describing the unexpected end of file

#### Scenario: Binary STL containing non-finite coordinates
- **WHEN** a binary STL facet contains `NaN` or `Infinity` for any vertex coordinate
- **THEN** the importer returns an explicit error rejecting the non-finite coordinates

### Requirement: ASCII STL Parsing
The system SHALL parse standard ASCII STL files containing facet definitions and vertex coordinate lines. The parser SHALL handle case-insensitive ASCII keywords (such as `solid`, `facet normal`, `outer loop`, `vertex`, `endloop`, `endfacet`, `endsolid`), accommodate mixed line endings (`\r\n` and `\n`), parse standard and scientific notation floating-point formats, and validate that all coordinates are finite numbers.

#### Scenario: Valid ASCII STL file is parsed
- **WHEN** a valid ASCII STL file path is provided to the importer
- **THEN** the system parses the facets and constructs a valid triangle mesh

#### Scenario: Auto-detection between ASCII and binary
- **WHEN** an STL file is provided without explicit format hint
- **THEN** the importer automatically detects whether the file is binary or ASCII even when a binary STL header begins with the ASCII string `solid`, and applies the correct parsing logic

#### Scenario: ASCII STL with uppercase keywords and scientific notation
- **WHEN** an ASCII STL file uses uppercase keywords (e.g., `VERTEX 1.23E-02 4.56E+01 -7.89`) and CRLF line endings
- **THEN** the parser successfully extracts all vertices and creates the mesh faces

#### Scenario: ASCII STL containing non-finite coordinates
- **WHEN** an ASCII STL line contains `NaN` or `Inf`
- **THEN** the importer returns an explicit error rejecting the invalid coordinates
