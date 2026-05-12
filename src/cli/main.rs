mod discovery;
mod runner;

use clap::Parser;
use stl23mf::logging::init_logger;
use stl23mf::repair::engine::RepairEngine;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Input STL or 3MF file or directory
    input: Option<String>,

    /// Output folder
    #[arg(short, long)]
    output_folder: Option<String>,

    /// Recursive processing
    #[arg(short, long)]
    recursive: bool,

    /// Verbose output
    #[arg(short, long)]
    verbose: bool,

    /// Paranoid repair mode (always use voxel remeshing)
    #[arg(long)]
    paranoid: bool,
    
    /// Overwrite existing files
    #[arg(long)]
    overwrite: bool,

    /// Number of parallel threads
    #[arg(long)]
    threads: Option<usize>,

    /// Enable low-memory mode
    #[arg(long)]
    low_memory: bool,

    /// Log format (text, json)
    #[arg(long, default_value = "text")]
    log_format: String,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    
    if args.log_format == "json" {
        // Simple override for now
    } else {
        init_logger(args.verbose);
    }

    let input_path_str = args.input.as_ref().ok_or_else(|| anyhow::anyhow!("No input provided"))?;
    let input_root = PathBuf::from(input_path_str);
    
    let output_root = args.output_folder.as_ref()
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            if input_root.is_dir() {
                input_root.clone()
            } else {
                // If it's a file, we want the directory it resides in
                input_root.parent()
                    .map(|p| if p.as_os_str().is_empty() { PathBuf::from(".") } else { p.to_path_buf() })
                    .unwrap_or_else(|| PathBuf::from("."))
            }
        });

    let files = discovery::discover_files(&input_root, args.recursive);
    println!("Found {} files to process.", files.len());

    let engine = RepairEngine::new(args.paranoid, None, args.low_memory);

    runner::run_batch(files, &input_root, &output_root, &engine, args.overwrite, args.threads)?;

    Ok(())
}
