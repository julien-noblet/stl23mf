use thiserror::Error;

#[derive(Error, Debug)]
pub enum Stl23mfError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("STL parsing error: {0}")]
    StlParse(String),

    #[error("3MF error: {0}")]
    Threemf(String),

    #[error("Repair failed: {0}")]
    RepairFailed(String),

    #[error("Validation failed: {0}")]
    ValidationFailed(String),

    #[error("Invalid argument: {0}")]
    InvalidArgument(String),

    #[error("Dependent defect blocked: {0}")]
    DependentDefectBlocked(String),

    #[error("Repair validation failed: {0}")]
    RepairValidationFailed(String),

    #[error("VRAM Out-of-Memory: {0}")]
    GpuOutOfMemory(String),

    #[error("GPU initialization failed: {0}")]
    GpuInitFailed(String),

    #[error("Unknown error: {0}")]
    Unknown(String),
}

pub type Result<T> = std::result::Result<T, Stl23mfError>;
