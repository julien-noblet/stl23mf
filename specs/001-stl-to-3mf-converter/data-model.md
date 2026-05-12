# Data Model: stl23mf

## Core Entities

### 1. Mesh (Internal Representation)
- **vertices**: `Vec<Point3<f32>>` (Unique points)
- **indices**: `Vec<[u32; 3]>` (Triangle connections)
- **normals**: `Vec<Vector3<f32>>` (Face normals)
- **metadata**: `HashMap<String, String>`

### 2. ThreemfObject
- **id**: `u32`
- **mesh**: `Mesh`
- **components**: `Vec<Component>` (for assemblies)
- **properties**: `ObjectProperties` (Color, Material)

### 3. RepairConfig
- **strategy**: `Enum` (TopologicalOnly, VoxelOnly, Hybrid)
- **voxel_resolution**: `Option<f32>` (Grid size)
- **paranoid**: `bool` (Force voxel remeshing)
- **min_hole_size**: `f32` (Filter for topological repair)

### 4. ConversionJob
- **source**: `PathBuf`
- **destination**: `PathBuf`
- **status**: `Enum` (Pending, Processing, Completed, Failed)
- **progress**: `f32` (0.0 to 1.0)

## State Transitions
1. **Loading**: `File` -> `RawMesh` (mmap)
2. **Analysis**: `RawMesh` -> `Mesh` (Validation report: holes, manifold status)
3. **Repair**: `Mesh` + `RepairConfig` -> `RepairedMesh`
4. **Export**: `RepairedMesh` -> `lib3mf::Model` -> `.3mf` (ZIP/XML)
