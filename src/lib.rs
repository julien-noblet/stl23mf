pub mod batch;
pub mod cli;
pub mod error;
pub mod io;
pub mod mesh;
pub mod progress;
pub mod repair;
pub mod thumbnail;

pub use cli::Cli;
pub use progress::ProgressReporter;

pub use batch::{
    BatchAction, BatchItemReport, BatchProcessor, BatchStatus, BatchSummary, FileType,
};
pub use error::{Error, Result};
pub use mesh::{Mesh, Triangle, Vertex};
pub use repair::{
    simplify_mesh, MeshHealth, RepairLevel, RepairPipeline, RepairReport, SimplifyOptions,
    SimplifyPreset,
};
pub use thumbnail::{generate_thumbnail, preview_thumbnail, ThumbnailOptions};
