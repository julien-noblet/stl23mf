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
    let total_files = files.len();

    let pb = if !is_json {
        let bar = ProgressBar::new(total_files as u64);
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

        use std::io::IsTerminal;
        let progress_callback = if is_json {
            let file_name_str = input_file
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            Some(std::sync::Arc::new(move |progress: stl23mf::repair::progress::VoxelProgress| {
                stl23mf::logging::json::log_json(
                    "voxel_progress",
                    serde_json::json!({
                        "file": file_name_str,
                        "stage": progress.stage,
                        "current_chunk": progress.current_chunk,
                        "total_chunks": progress.total_chunks,
                        "progress": progress.progress,
                    }),
                );
            }) as stl23mf::repair::progress::ProgressCallback)
        } else if std::io::stderr().is_terminal() && total_files == 1 {
            let progress_bar = ProgressBar::new(100);
            progress_bar.set_style(
                ProgressStyle::default_bar()
                    .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}% ({msg})")
                    .unwrap()
                    .progress_chars("#>-"),
            );
            let pb_clone = progress_bar.clone();
            Some(std::sync::Arc::new(move |progress: stl23mf::repair::progress::VoxelProgress| {
                let percent = (progress.progress * 100.0) as u64;
                pb_clone.set_position(percent);
                pb_clone.set_message(progress.stage.clone());
                if percent >= 100 {
                    pb_clone.finish_and_clear();
                }
            }) as stl23mf::repair::progress::ProgressCallback)
        } else {
            None
        };

        let start_time = std::time::Instant::now();
        convert_stl_to_3mf(&input_file, &output_file, engine, progress_callback)?;
        let duration = start_time.elapsed();

        if engine.config.use_gpu {
            if is_json {
                stl23mf::logging::json::log_json(
                    "gpu_execution_summary",
                    serde_json::json!({
                        "file": input_file.file_name().unwrap_or_default().to_string_lossy(),
                        "duration_ms": duration.as_millis(),
                        "backend": format!("{:?}", engine.config.gpu_backend),
                    }),
                );
            } else {
                eprintln!(
                    "GPU execution completed in {:.2}s ({:?}).",
                    duration.as_secs_f64(),
                    engine.config.gpu_backend
                );
            }
        }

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
