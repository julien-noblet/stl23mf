# threemf-import Specification

## Purpose

Enables reading and deserializing 3MF file packages to extract 3D mesh geometry into an in-memory representation.

## Requirements

### Requirement: 3MF Archive Reading
The system SHALL open OPC ZIP archives conforming to the 3MF specification and locate the primary 3D model XML part (via `_rels/.rels` target or standard `3D/3dmodel.model` fallback). The archive locator SHALL normalize archive entry paths to tolerate both forward slash (`/`) and Windows backslash (`\`) directory separators.

#### Scenario: Valid 3MF archive extraction
- **WHEN** a valid 3MF file path or byte buffer is provided to the importer
- **THEN** the system extracts and locates the primary 3D model XML document

#### Scenario: Invalid or corrupt zip archive
- **WHEN** an uncompressed or corrupt file is provided to the 3MF reader
- **THEN** the system returns an explicit error describing the invalid archive format

#### Scenario: 3MF archive containing Windows-style path separators
- **WHEN** a 3MF archive defines its model entry or thumbnail with backslashes (e.g. `3D\3dmodel.model` or `Metadata\thumbnail.png`)
- **THEN** the importer normalizes paths and successfully resolves and reads the model and metadata

### Requirement: 3MF Mesh XML Parsing
The system SHALL parse `<vertices>` and `<triangles>` elements inside the model's `<mesh>` definitions, as well as `<components>` and child `<component>` elements within `<object>` definitions, populating an in-memory `Mesh` structure with 3D coordinates and triangle indices. The parser SHALL recognize both self-closing elements (`<vertex ... />`) and paired start/end tags (`<vertex ...></vertex>`), and SHALL ignore XML namespace prefixes (e.g., `<m:vertex>`, `<m:triangle>`). When parsing triangles, the system SHALL validate that referenced vertex indices are within the valid vertex index range of the object, returning an explicit error if an index is out-of-bounds rather than allowing an invalid reference. When an object contains `<components>`, the system SHALL recursively resolve referenced component objects into triangle meshes. When `<component>` or `<build><item>` specifies a `transform` attribute containing 12 space-delimited floats, the system SHALL apply the corresponding 4x3 affine transformation matrix to all transformed vertex coordinates.

#### Scenario: Parse single-object mesh
- **WHEN** the 3D model XML contains an `<object>` with `<mesh>` having N vertices and M triangles
- **THEN** the importer returns a `Mesh` instance with corresponding vertices and triangles

#### Scenario: Parse multi-object meshes
- **WHEN** the 3D model XML contains multiple `<object>` definitions referenced in the build item list
- **THEN** the importer combines the meshes into a unified in-memory `Mesh` structure with properly offset vertex indices

#### Scenario: Parse component-based assembly objects
- **WHEN** the 3D model XML contains an `<object>` composed of `<components>` referencing other object IDs
- **THEN** the importer resolves the referenced object meshes, combines them into the assembly object mesh, and preserves all vertices and triangles

#### Scenario: Apply affine transform matrix on component or build item
- **WHEN** a `<component>` or `<build><item>` defines a `transform="m00 m01 m02 m10 m11 m12 m20 m21 m22 m30 m31 m32"` attribute
- **THEN** the importer multiplies every vertex $[x, y, z]$ by the affine transform matrix before adding it to the combined mesh

#### Scenario: Parse non-self-closing tags and prefixed namespaces
- **WHEN** the 3MF XML contains `<m:vertex x="1" y="2" z="3"></m:vertex>` or `<m:triangle v1="0" v2="1" v3="2"></m:triangle>`
- **THEN** the parser successfully extracts the vertices and triangles without dropping geometry

#### Scenario: Reject out-of-bounds triangle vertex indices
- **WHEN** a 3MF triangle references a vertex index $v \ge \text{vertex\_count}$
- **THEN** the importer returns an explicit error reporting invalid vertex indexing without panicking

### Requirement: 3MF Thumbnail Extraction
The system SHALL inspect OPC package relationships and archive entries when loading a 3MF file to detect and extract any embedded thumbnail image bytes.

#### Scenario: Existing thumbnail discovered in 3MF archive
- **WHEN** a 3MF file containing an entry at `Metadata/thumbnail.png` (or defined in `_rels/.rels` with thumbnail relation type) is read
- **THEN** the system extracts the raw image bytes alongside the loaded mesh

#### Scenario: 3MF archive without thumbnail
- **WHEN** a 3MF file containing no thumbnail relationship or entry is read
- **THEN** the reader successfully loads the mesh and reports that no thumbnail is present
