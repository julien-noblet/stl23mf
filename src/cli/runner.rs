use crate::discovery::get_output_path;
use indicatif::{ProgressBar, ProgressStyle};
use rayon::prelude::*;
use std::fs;
use std::path::{Path, PathBuf};
use stl23mf::conversion::convert_stl_to_3mf;
use stl23mf::repair::engine::RepairEngine;

pub fn run_batch(
    files: Vec<PathBuf>,
    input_root: &Path,
    output_root: &Path,
    engine: &RepairEngine,
    overwrite: bool,
    threads: Option<usize>,
) -> anyhow::Result<()> {
    if let Some(t) = threads {
        rayon::ThreadPoolBuilder::new()
            .num_threads(t)
            .build_global()
            .ok();
    }

    let is_json = engine.log_format == "json";

    let pb = if !is_json {
        let bar = ProgressBar::new(files.len() as u64);
        bar.set_style(ProgressStyle::default_bar()
            .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} ({eta}) {msg}")?
            .progress_chars("#>-"));
        Some(bar)
    } else {
        None
    };

    let result: Result<(), anyhow::Error> = files.into_par_iter().try_for_each(|input_file| {
        let output_file = get_output_path(&input_file, input_root, output_root);

        if output_file.exists() && !overwrite {
            if let Some(ref bar) = pb {
                bar.inc(1);
            }
            return Ok(());
        }

        if let Some(parent) = output_file.parent() {
            if let Err(e) = fs::create_dir_all(parent) {
                if !is_json {
                    eprintln!("Error creating directory {:?}: {}", parent, e);
                }
            }
        }

        if let Some(ref bar) = pb {
            bar.set_message(format!(
                "Processing {:?}",
                input_file.file_name().unwrap_or_default()
            ));
        }

        convert_stl_to_3mf(&input_file, &output_file, engine)?;

        if let Some(ref bar) = pb {
            bar.inc(1);
        }
        Ok(())
    });

    result?;

    if let Some(ref bar) = pb {
        bar.finish_with_message("Batch processing complete.");
    }
    Ok(())
}
