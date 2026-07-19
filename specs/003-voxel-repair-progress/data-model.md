# Data Model: Voxel Repair Progress

This document describes the data structures used to track and serialize progress status during voxel remeshing.

## 1. VoxelProgress (Struct)

Represents the instantaneous progress status of a voxel-based repair operation.

### Fields

| Field Name | Type | Description | Constraints |
|---|---|---|---|
| `stage` | `String` | Description of the active phase (e.g. "Remeshing", "Hole Filling"). | Must be a non-empty string. |
| `current_chunk` | `Option<usize>` | The 1-indexed number of the spatial chunk currently being processed. | Only set in low-memory chunked mode. |
| `total_chunks` | `Option<usize>` | The total count of spatial chunks to process. | Only set in low-memory chunked mode. Must be $\ge 1$. |
| `progress` | `f32` | Overall completion ratio represented as a value between $0.0$ and $1.0$. | Must lie in the range $[0.0, 1.0]$. |

### State Transitions

```mermaid
state_chart
[*] --> Initializing : Start voxel repair
Initializing --> RemeshingGlobal : Global mode selected
Initializing --> RemeshingChunked : Low-memory mode + large mesh
RemeshingChunked --> RemeshingChunked : Process chunk (current_chunk incremented, progress updated)
RemeshingChunked --> HoleFilling : All chunks processed
RemeshingGlobal --> HoleFilling : Global remesh finished
HoleFilling --> Completed : Holes filled & verified
Completed --> [*]
```

## 2. ProgressCallback (Type Alias)

A thread-safe function reference used to dispatch progress events from the core library modules.

```rust
pub type ProgressCallback = std::sync::Arc<dyn Fn(VoxelProgress) + Send + Sync>;
```
