use std::path::PathBuf;
use std::process;

use clap::Parser;
use stl23mf::batch::{BatchProcessor, StdinPrompt};
use stl23mf::io::{load_mesh, write_3mf_to_file};
use stl23mf::{RepairLevel, RepairPipeline, SimplifyOptions, SimplifyPreset};

#[derive(Parser, Debug)]
#[command(
    name = "stl23mf",
    about = "Convert STL files to 3MF format and repair 3D meshes",
    version
)]
struct Cli {
    /// Input STL or 3MF file or directory path
    #[arg(value_name = "INPUT")]
    input: PathBuf,

    /// Output 3MF file or directory path (defaults to input path with .3mf extension)
    #[arg(short, long, value_name = "OUTPUT")]
    output: Option<PathBuf>,

    /// Overwrite existing output files without prompting
    #[arg(short, long)]
    force: bool,

    /// Repair level to apply: none, light, medium, max
    #[arg(short, long, default_value = "light", value_name = "LEVEL")]
    repair: String,

    /// Distance tolerance (epsilon) for vertex welding
    #[arg(long, default_value_t = 1e-4, value_name = "EPSILON")]
    weld_tolerance: f32,

    /// Maximum face count threshold for orphan island removal
    #[arg(long, default_value_t = 4, value_name = "COUNT")]
    min_island_faces: usize,

    /// Simplify mesh using Quadric Error Metrics with detail preset (extra-high, high, medium, low, extra-low)
    #[arg(
        long,
        value_name = "PRESET",
        num_args = 0..=1,
        default_missing_value = "extra-high"
    )]
    simplify: Option<String>,

    /// Target decimation percentage (0 to 100%)
    #[arg(long, value_name = "PERCENT")]
    decimate: Option<f32>,
}

fn run(cli: Cli) -> Result<(), Box<dyn std::error::Error>> {
    if !cli.input.exists() {
        return Err(format!("Input file not found: {}", cli.input.display()).into());
    }

    let level: RepairLevel = cli.repair.parse()?;

    let simplify_opts = if cli.simplify.is_some() || cli.decimate.is_some() {
        let preset = if let Some(ref p) = cli.simplify {
            Some(p.parse::<SimplifyPreset>()?)
        } else if cli.decimate.is_some() {
            None
        } else {
            Some(SimplifyPreset::ExtraHigh)
        };
        Some(SimplifyOptions {
            preset,
            max_error: None,
            decimate_ratio: cli.decimate,
        })
    } else {
        None
    };

    // Directory batch processing mode
    if cli.input.is_dir() {
        println!("Scanning directory: {}", cli.input.display());
        let processor = BatchProcessor::new(cli.input)
            .with_output_dir(cli.output)
            .with_repair(level, cli.weld_tolerance)
            .with_min_island_faces(cli.min_island_faces)
            .with_simplify_options(simplify_opts)
            .with_force(cli.force);

        let mut prompt = StdinPrompt;
        let summary = processor.run(&mut prompt)?;
        summary.print();

        if summary.total_errors() > 0 {
            return Err(format!(
                "Batch processing completed with {} error(s)",
                summary.total_errors()
            )
            .into());
        }

        return Ok(());
    }

    // Single file processing mode
    let output_path = cli.output.unwrap_or_else(|| {
        let mut p = cli.input.clone();
        p.set_extension("3mf");
        p
    });

    let mut mesh = load_mesh(&cli.input)?;

    println!(
        "Loaded mesh: {} vertices, {} triangles",
        mesh.vertex_count(),
        mesh.triangle_count()
    );

    if level != RepairLevel::None || simplify_opts.is_some() {
        println!(
            "Applying mesh repair (level: {:?}, weld tolerance: {})...",
            level, cli.weld_tolerance
        );
        let mut pipeline = RepairPipeline::new(level)
            .with_weld_tolerance(cli.weld_tolerance)
            .with_min_island_faces(cli.min_island_faces);
        if let Some(opts) = simplify_opts {
            pipeline = pipeline.with_simplify_options(opts);
        }
        let report = pipeline.apply(&mut mesh);
        let mut details = Vec::new();
        details.push(format!(
            "welded {} vertices (final: {})",
            report.vertices_welded, report.final_vertices
        ));
        if report.degenerate_faces_removed > 0 {
            details.push(format!(
                "removed {} degenerate faces",
                report.degenerate_faces_removed
            ));
        }
        if report.duplicate_faces_removed > 0 {
            details.push(format!(
                "removed {} duplicate faces",
                report.duplicate_faces_removed
            ));
        }
        if report.internal_faces_removed > 0 {
            details.push(format!(
                "removed {} internal faces",
                report.internal_faces_removed
            ));
        }
        if report.holes_capped > 0 {
            details.push(format!("capped {} holes", report.holes_capped));
        }
        if report.islands_removed > 0 {
            details.push(format!(
                "removed {} orphan island faces",
                report.islands_removed
            ));
        }
        if report.seams_split > 0 {
            details.push(format!("split {} tangent seams", report.seams_split));
        }
        if report.triangles_simplified > 0 {
            details.push(format!(
                "simplified {} triangles",
                report.triangles_simplified
            ));
        }
        details.push(format!("final triangles: {}", report.final_triangles));
        details.push(format!("flipped {} normals", report.normals_flipped));
        println!("Repair report: {}", details.join(", "));
    }

    println!("Writing 3MF to: {}", output_path.display());
    write_3mf_to_file(&output_path, &mesh)?;

    println!("Operation completed successfully.");
    Ok(())
}

fn main() {
    let cli = Cli::parse();
    if let Err(e) = run(cli) {
        eprintln!("Error: {}", e);
        process::exit(1);
    }
}
