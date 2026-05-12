use crate::discovery::get_output_path;
use stl23mf::repair::engine::RepairEngine;
use stl23mf::conversion::convert_stl_to_3mf;
use rayon::prelude::*;
use std::path::{Path, PathBuf};
use std::fs;
use indicatif::{ProgressBar, ProgressStyle};

pub fn run_batch(
    files: Vec<PathBuf>,
    input_root: &Path,
    output_root: &Path,
    engine: &RepairEngine,
    overwrite: bool,
    threads: Option<usize>,
) -> anyhow::Result<()> {
    if let Some(t) = threads {
        rayon::ThreadPoolBuilder::new().num_threads(t).build_global().ok();
    }

    let pb = ProgressBar::new(files.len() as u64);
    pb.set_style(ProgressStyle::default_bar()
        .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} ({eta}) {msg}")?
        .progress_chars("#>-"));

    files.into_par_iter().for_each(|input_file| {
        let output_file = get_output_path(&input_file, input_root, output_root);
        
        if output_file.exists() && !overwrite {
            pb.inc(1);
            return;
        }

        if let Some(parent) = output_file.parent() {
            if let Err(e) = fs::create_dir_all(parent) {
                eprintln!("Error creating directory {:?}: {}", parent, e);
            }
        }

        pb.set_message(format!("Processing {:?}", input_file.file_name().unwrap_or_default()));
        
        // Log the paths for debugging
        // eprintln!("Debug: {:?} -> {:?}", input_file, output_file);

        if let Err(e) = convert_stl_to_3mf(&input_file, &output_file, engine) {
            eprintln!("Failed to process {:?}: {}", input_file, e);
        }
        pb.inc(1);
    });

    pb.finish_with_message("Batch processing complete.");
    Ok(())
}
