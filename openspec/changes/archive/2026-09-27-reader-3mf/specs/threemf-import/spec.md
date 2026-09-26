# Spec Delta: threemf-import

## Purpose

Enables reading and deserializing 3MF file packages to extract 3D mesh geometry into an in-memory representation.

## ADDED Requirements

### Requirement: 3MF Archive Reading
The system SHALL open OPC ZIP archives conforming to the 3MF specification and locate the primary 3D model XML part (via `_rels/.rels` target or standard `3D/3dmodel.model` fallback).

#### Scenario: Valid 3MF archive extraction
- **WHEN** a valid 3MF file path or byte buffer is provided to the importer
- **THEN** the system extracts and locates the primary 3D model XML document

#### Scenario: Invalid or corrupt zip archive
- **WHEN** an uncompressed or corrupt file is provided to the 3MF reader
- **THEN** the system returns an explicit error describing the invalid archive format

### Requirement: 3MF Mesh XML Parsing
The system SHALL parse `<vertices>` and `<triangles>` elements inside the model's `<mesh>` definitions and populate an in-memory `Mesh` structure with 3D coordinates and triangle indices.

#### Scenario: Parse single-object mesh
- **WHEN** the 3D model XML contains an `<object>` with `<mesh>` having N vertices and M triangles
- **THEN** the importer returns a `Mesh` instance with corresponding vertices and triangles

#### Scenario: Parse multi-object meshes
- **WHEN** the 3D model XML contains multiple `<object>` definitions referenced in the build item list
- **THEN** the importer combines the meshes into a unified in-memory `Mesh` structure with properly offset vertex indices
