# Library API Contract: libstl23mf

## Crate: `libstl23mf`

## Modules

### `conversion`
Handle STL and 3MF file formats.

```rust
pub struct Converter {
    pub config: ConverterConfig,
}

impl Converter {
    pub fn new(config: ConverterConfig) -> Self;
    pub fn stl_to_3mf(&self, input: &Path, output: &Path) -> Result<ConversionSummary, Stl23mfError>;
}
```

### `repair`
Core mesh repair logic.

```rust
pub struct RepairEngine {
    pub strategy: RepairStrategy,
}

impl RepairEngine {
    pub fn validate(&self, mesh: &Mesh) -> ValidationReport;
    pub fn repair(&self, mesh: Mesh) -> Result<Mesh, RepairError>;
}
```

### `models`
Geometric and 3MF domain models.

```rust
pub struct Mesh {
    pub vertices: Vec<[f32; 3]>,
    pub triangles: Vec<[u32; 3]>,
}

pub enum RepairStrategy {
    Topological,
    VoxelRemeshing,
    Hybrid,
}
```

## Error Handling
Custom `Stl23mfError` enum encompassing:
- `IoError(std::io::Error)`
- `ParsingError(String)`
- `RepairFailed(String)`
- `NonManifoldExportBlocked`
