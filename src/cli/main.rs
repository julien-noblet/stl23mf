mod discovery;
mod runner;

use clap::Parser;
use std::path::PathBuf;
use stl23mf::error::Stl23mfError;
use stl23mf::logging::init_logger;
use stl23mf::repair::engine::RepairEngine;
use stl23mf::repair::RepairConfig;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Input STL or 3MF file or directory (positional)
    input: Option<String>,

    /// Explicit named input path (mutually exclusive with positional input)
    #[arg(long = "input")]
    input_named: Option<String>,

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

    /// Maximum RAM budget for voxel repair (examples: 8G, 4096M). Higher values can improve output quality but use more memory.
    #[arg(long)]
    max_ram: Option<String>,

    /// Log format (text, json)
    #[arg(long, default_value = "text")]
    log_format: String,

    /// Selective repair types to run (comma-separated list)
    #[arg(long = "repair-only")]
    repair_only: Option<String>,

    /// Enable GPU-accelerated voxel repair. Automatically falls back to CPU if no GPU is available.
    #[arg(long)]
    gpu: bool,

    /// Specify the GPU backend to use (cuda, vulkan, auto)
    #[arg(long = "gpu-backend", default_value = "auto")]
    gpu_backend: stl23mf::repair::GpuBackend,
}

fn run(args: &Args) -> anyhow::Result<()> {
    let positional_input = args.input.as_ref();
    let named_input = args.input_named.as_ref();

    if positional_input.is_some() && named_input.is_some() {
        return Err(anyhow::Error::new(Stl23mfError::InvalidArgument(
            "Cannot specify both positional input and --input named flag.".into(),
        )));
    }

    let input_path_str = positional_input.or(named_input).ok_or_else(|| {
        Stl23mfError::InvalidArgument("No input file or directory provided.".into())
    })?;

    let input_root = PathBuf::from(input_path_str);

    let output_root = args
        .output_folder
        .as_ref()
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            if input_root.is_dir() {
                input_root.clone()
            } else {
                input_root
                    .parent()
                    .map(|p| {
                        if p.as_os_str().is_empty() {
                            PathBuf::from(".")
                        } else {
                            p.to_path_buf()
                        }
                    })
                    .unwrap_or_else(|| PathBuf::from("."))
            }
        });

    // Check precedence/conflicts (T017)
    if args.paranoid && args.repair_only.is_some() {
        return Err(anyhow::Error::new(Stl23mfError::InvalidArgument(
            "Cannot specify both --paranoid and --repair-only.".into(),
        )));
    }

    // Configure selective repair settings
    let mut config = RepairConfig::default();
    if let Some(ref repair_str) = args.repair_only {
        config.repair_naked_edges = false;
        config.repair_planar_holes = false;
        config.repair_non_planar_holes = false;
        config.repair_non_manifold_edges = false;
        config.repair_inverted_normals = false;
        config.repair_duplicate_faces = false;
        config.repair_degenerate_faces = false;
        config.repair_disjoint_shells = false;

        let parts = repair_str.split(',');
        for part in parts {
            let trimmed = part.trim();
            match trimmed {
                "naked-edges" => config.repair_naked_edges = true,
                "planar-holes" => config.repair_planar_holes = true,
                "non-planar-holes" => config.repair_non_planar_holes = true,
                "non-manifold-edges" => config.repair_non_manifold_edges = true,
                "inverted-normals" => config.repair_inverted_normals = true,
                "duplicate-faces" => config.repair_duplicate_faces = true,
                "degenerate-faces" => config.repair_degenerate_faces = true,
                "disjoint-shells" => config.repair_disjoint_shells = true,
                other => {
                    return Err(anyhow::Error::new(Stl23mfError::InvalidArgument(
                        format!("Unrecognized repair type '{}'. Supported types: naked-edges, planar-holes, non-planar-holes, non-manifold-edges, inverted-normals, duplicate-faces, degenerate-faces, disjoint-shells.", other)
                    )));
                }
            }
        }
    }

    config.use_gpu = args.gpu;
    config.gpu_backend = args.gpu_backend;
    config.gpu = Some(stl23mf::repair::GpuConfig {
        use_gpu: args.gpu,
        backend: args.gpu_backend,
        vram_limit: None,
    });

    let files = discovery::discover_files(&input_root, args.recursive);
    if args.log_format != "json" {
        println!("Found {} files to process.", files.len());
    }

    let max_ram_bytes = args
        .max_ram
        .as_deref()
        .map(stl23mf::repair::voxel::parse_ram_limit)
        .transpose()?;

    let safe_cap = stl23mf::repair::voxel::detect_runtime_safe_cap_bytes()
        .unwrap_or(6u64 * 1024 * 1024 * 1024);
    let max_ram_bytes = max_ram_bytes.map(|value| {
        if value > safe_cap && args.log_format != "json" {
            eprintln!(
                "Requested --max-ram is above current safe cap (MemAvailable); it will be clamped to {} MiB to reduce OOM risk.",
                safe_cap / (1024 * 1024)
            );
        }
        value.min(safe_cap)
    });

    if let Some(max_ram) = max_ram_bytes {
        if args.log_format != "json" {
            println!("Using voxel RAM budget of {} MiB.", max_ram / (1024 * 1024));
        }
    }

    let engine = RepairEngine::new(
        args.paranoid,
        None,
        args.low_memory,
        max_ram_bytes,
        args.log_format.clone(),
        config,
    );

    runner::run_batch(
        files,
        &input_root,
        &output_root,
        &engine,
        args.overwrite,
        args.threads,
    )?;

    Ok(())
}

fn main() {
    let args = Args::parse();

    if args.log_format == "json" {
        // No text logger init for json output
    } else {
        init_logger(args.verbose);
    }

    if let Err(e) = run(&args) {
        let mut exit_code = 1;

        let (event_name, err_msg) = if let Some(err) = e.downcast_ref::<Stl23mfError>() {
            match err {
                Stl23mfError::InvalidArgument(msg) => {
                    exit_code = 2;
                    ("invalid_argument", msg.clone())
                }
                Stl23mfError::DependentDefectBlocked(msg) => {
                    exit_code = 3;
                    ("dependent_defect_blocked", msg.clone())
                }
                Stl23mfError::RepairValidationFailed(msg) => {
                    exit_code = 4;
                    ("repair_validation_failed", msg.clone())
                }
                Stl23mfError::Io(io_err) => ("io_error", io_err.to_string()),
                other => ("general_error", other.to_string()),
            }
        } else {
            ("general_error", e.to_string())
        };

        if args.log_format == "json" {
            let entry = stl23mf::logging::json::LogEntry {
                timestamp: chrono::Utc::now(),
                level: "FATAL".to_string(),
                event: event_name.to_string(),
                data: serde_json::json!({ "message": err_msg }),
            };
            if let Ok(json) = serde_json::to_string(&entry) {
                println!("{}", json);
            }
        } else {
            eprintln!("FATAL Error ({}): {}", event_name, err_msg);
        }

        std::process::exit(exit_code);
    }
}
