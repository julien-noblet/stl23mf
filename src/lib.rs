pub mod batch;
pub mod cli;
pub mod error;
pub mod io;
pub mod mesh;
pub mod progress;
pub mod repair;
#[cfg(test)]
pub(crate) mod test_helpers;
pub mod thumbnail;

pub use cli::Cli;
pub use progress::ProgressReporter;

pub use batch::{
    BatchAction, BatchItemReport, BatchProcessor, BatchStatus, BatchSummary, FileType,
};
pub use error::{Error, Result};
pub use mesh::{Mesh, Triangle, Vertex};
pub use repair::{
    MeshHealth, RepairLevel, RepairPipeline, RepairReport, SimplifyOptions, SimplifyPreset,
    simplify_mesh,
};
pub use thumbnail::{ThumbnailOptions, generate_thumbnail, preview_thumbnail};
