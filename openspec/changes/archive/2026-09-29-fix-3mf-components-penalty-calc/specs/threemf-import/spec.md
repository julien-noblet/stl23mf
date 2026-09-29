# Spec Delta

## MODIFIED Requirements

### Requirement: 3MF Mesh XML Parsing
The system SHALL parse `<vertices>` and `<triangles>` elements inside the model's `<mesh>` definitions, as well as `<components>` and child `<component>` elements within `<object>` definitions, populating an in-memory `Mesh` structure with 3D coordinates and triangle indices. When an object contains `<components>`, the system SHALL recursively resolve referenced component objects into triangle meshes. When `<component>` or `<build><item>` specifies a `transform` attribute containing 12 space-delimited floats, the system SHALL apply the corresponding 4x3 affine transformation matrix to all transformed vertex coordinates.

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
