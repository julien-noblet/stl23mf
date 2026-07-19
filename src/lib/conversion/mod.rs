pub mod stl;
pub mod threemf;

use crate::error::Result;
use crate::repair::engine::RepairEngine;
use crate::repair::progress::ProgressCallback;
use std::path::Path;

pub fn convert_stl_to_3mf<P: AsRef<Path>>(
    input: P,
    output: P,
    engine: &RepairEngine,
    progress_callback: Option<ProgressCallback>,
) -> Result<()> {
    let mesh = stl::read_stl(&input)?;
    let file_name = input
        .as_ref()
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("unknown");
    let repaired_mesh = engine.repair(mesh, file_name, progress_callback)?;
    threemf::write_threemf(output, &repaired_mesh)?;
    Ok(())
}
