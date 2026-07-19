use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VoxelProgress {
    pub stage: String,
    pub current_chunk: Option<usize>,
    pub total_chunks: Option<usize>,
    pub progress: f32,
}

pub type ProgressCallback = std::sync::Arc<dyn Fn(VoxelProgress) + Send + Sync>;
