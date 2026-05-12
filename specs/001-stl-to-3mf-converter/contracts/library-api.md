# Library API Contract: libstl23mf

The core logic of `stl23mf` is encapsulated in a Rust library to enable reuse and testability.

## Core Traits & Types

```rust
pub enum RepairTier {
    None,       // No repair needed
    Topological, // Simple hole filling / vertex welding
    Voxel,      // Robust remeshing (MDC)
}

pub struct Mesh {
    pub vertices: Vec<[f32; 3]>,
    pub indices: Vec<[u32; 3]>,
}

pub struct ProcessingOptions {
    pub parallel: bool,
    pub low_memory: bool,
    pub repair_strategy: RepairTier,
    pub preserve_metadata: bool,
}
```

## Public Functions

### 1. File I/O
```rust
pub fn load_mesh(path: &Path) -> Result<Assembly, Error>;
pub fn save_3mf(assembly: &Assembly, path: &Path) -> Result<(), Error>;
```

### 2. Mesh Processing
```rust
pub fn validate_mesh(mesh: &Mesh) -> Vec<MeshIssue>;
pub fn repair_mesh(mesh: &Mesh, tier: RepairTier) -> (Mesh, RepairTier);
```

### 3. Format Conversion
```rust
pub fn stl_to_3mf(stl: &StlMesh) -> Assembly;
```

## Error Handling

All public functions return `Result<T, Stl23mfError>`.
`Stl23mfError` is a custom enum implementing `std::error::Error` and provides:
- `IoError(std::io::Error)`
- `ParseError(String)`
- `InvalidGeometry(String)`
- `ComplianceError(String)` (ISO/ASTM 52915 violations)
