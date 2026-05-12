# Data Model: stl23mf

This document defines the core entities and data structures used by the `stl23mf` library and CLI.

## Core Entities

### 1. Mesh
The fundamental geometric representation.
- **Attributes**:
    - `vertices`: List of `Vec3` (float32).
    - `indices`: List of `u32` triplets (referencing vertices).
    - `normals`: (Optional) List of `Vec3` for lighting/export.
- **Constraints**:
    - Must be manifold for final 3MF export.
    - Vertices must be unique within a small epsilon to ensure connectivity.

### 2. Object
A wrapper for a Mesh with structural metadata.
- **Attributes**:
    - `mesh`: The geometric data.
    - `id`: Unique identifier (UUID or sequential).
    - `name`: Human-readable name.
    - `transform`: 4x4 Transformation matrix.
    - `material_id`: Reference to a Material definition.

### 3. Material
Visual and physical properties.
- **Attributes**:
    - `color`: RGBA (0.0 - 1.0).
    - `texture_id`: (Optional) Reference to a Media asset.
    - `metadata`: Key-value pairs for slicer-specific material settings.

### 4. Assembly (Multi-Object)
A hierarchical collection of Objects.
- **Attributes**:
    - `objects`: List of Objects.
    - `metadata`: Project-level settings (units, author, etc.).

### 5. Media Asset
Embedded non-geometric content.
- **Attributes**:
    - `id`: Unique identifier.
    - `data`: Binary blob (PNG, JPG).
    - `mime_type`: Content type.

### 6. Voxel Grid (Repair Buffer)
Intermediate volumetric representation used during the robust repair phase.
- **Attributes**:
    - `resolution`: Grid size (e.g., 256^3).
    - `bounds`: Bounding box of the original mesh.
    - `cells`: Bitset or Signed Distance Field (SDF) values.

## Relationships

- An **Assembly** contains many **Objects**.
- An **Object** contains one **Mesh**.
- An **Object** references one **Material**.
- A **Material** optionally references one **Media Asset**.
- A **Mesh** can be converted to a **Voxel Grid** and back to a new **Mesh** during repair.

## Validation Rules

### V1: Topological Validity
- No non-manifold edges (edges shared by more than 2 triangles).
- No self-intersecting facets.
- All normals must point outward (consistent winding).

### V2: 3MF Compliance (ISO/ASTM 52915)
- Every Object must have a valid ID.
- Materials must be referenced correctly by index.
- Media assets must be valid files within the 3MF ZIP container.

### V3: Resource Limits
- Peak memory usage during voxelization must respect the `--low-memory` flag (achieved by chunked processing or lower resolution).
