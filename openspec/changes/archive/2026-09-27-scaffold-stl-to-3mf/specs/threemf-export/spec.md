# Spec Delta: threemf-export

## Purpose

Enables packaging an in-memory 3D triangular mesh into a compliant 3MF file archive adhering to the 3D Manufacturing Format specification.

## ADDED Requirements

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
