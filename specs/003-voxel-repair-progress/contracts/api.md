# Interface Contracts: Voxel Repair Progress Bar (stl23mf)

This document defines the public interface contracts for both the core geometry library `libstl23mf` and the command-line interface `stl23mf` regarding voxel repair progress reporting.

---

## 1. Core Library API Contract (libstl23mf)

The library exposes progress state structures and allows consumers to subscribe to progress events.

### Data Structures

```rust
pub mod repair {
    pub mod progress {
        #[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
        pub struct VoxelProgress {
            pub stage: String,
            pub current_chunk: Option<usize>,
            pub total_chunks: Option<usize>,
            pub progress: f32,
        }

        pub type ProgressCallback = std::sync::Arc<dyn Fn(VoxelProgress) + Send + Sync>;
    }
}
```

### Signature Changes

The `repair_voxel_with_mode` function is updated to accept an optional thread-safe callback:

```rust
pub mod repair {
    pub mod voxel {
        use super::progress::ProgressCallback;
        use crate::models::mesh::Mesh;
        use crate::error::Result;

        pub fn repair_voxel_with_mode(
            mesh: Mesh,
            resolution: Option<f32>,
            low_memory: bool,
            max_ram_bytes: Option<u64>,
            progress_callback: Option<ProgressCallback>,
        ) -> Result<Mesh>;
    }
}
```

---

## 2. Command-Line Interface (CLI) Schema Contract

When `--log-format json` is enabled, the CLI emits progress events in structured JSON format to stdout.

### CLI Progress Output Schema (JSON Log Format)

Each progress update produces a log entry under the `voxel_progress` event:

```json
{
  "level": "INFO",
  "timestamp": "2026-07-19T10:24:00Z",
  "event": "voxel_progress",
  "data": {
    "stage": "Remeshing chunk 1/5",
    "current_chunk": 1,
    "total_chunks": 5,
    "progress": 0.2
  }
}
```

In standard text mode (interactive TTY), progress is rendered on `stderr` using `indicatif` and does not output raw ANSI codes when redirected.
