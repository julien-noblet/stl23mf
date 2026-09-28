use std::io::{IsTerminal, Write};
use std::path::PathBuf;
use std::process;

use clap::Parser;
use stl23mf::batch::{BatchProcessor, StdinPrompt};
use stl23mf::io::{load_mesh, write_3mf_to_file};
use stl23mf::{MeshHealth, RepairLevel, RepairPipeline, RepairReport, SimplifyOptions, SimplifyPreset};

#[derive(Parser, Debug, Clone)]
#[command(
    name = "stl23mf",
    about = "Convert STL files to 3MF format and repair 3D meshes",
    version
)]
pub struct Cli {
    /// Input STL or 3MF file or directory path
    #[arg(value_name = "INPUT")]
    pub input: PathBuf,

    /// Output 3MF file or directory path (defaults to input path with .3mf extension)
    #[arg(short, long, value_name = "OUTPUT")]
    pub output: Option<PathBuf>,

    /// Overwrite existing output files without prompting
    #[arg(short, long)]
    pub force: bool,

    /// Repair level to apply: none, light, medium, max, extra, ultra (ultra is volumetric and manual-only)
    #[arg(short, long, default_value = "light", value_name = "LEVEL")]
    pub repair: String,

    /// Distance tolerance (epsilon) for vertex welding
    #[arg(long, default_value_t = 1e-4, value_name = "EPSILON")]
    pub weld_tolerance: f32,

    /// Maximum face count threshold for orphan island removal
    #[arg(long, default_value_t = 4, value_name = "COUNT")]
    pub min_island_faces: usize,

    /// Simplify mesh using Quadric Error Metrics with detail preset (extra-high, high, medium, low, extra-low)
    #[arg(
        long,
        value_name = "PRESET",
        num_args = 0..=1,
        default_missing_value = "extra-high"
    )]
    pub simplify: Option<String>,

    /// Target decimation percentage (0 to 100%)
    #[arg(long, value_name = "PERCENT")]
    pub decimate: Option<f32>,

    /// Automatically escalate repair levels without prompting if mesh is not manifold (escalates up to extra and simplify)
    #[arg(long, conflicts_with = "non_interactive")]
    pub auto_heal: bool,

    /// Disable interactive prompts and keep the requested repair level without escalation
    #[arg(long, conflicts_with = "auto_heal")]
    pub non_interactive: bool,

    /// Increase output verbosity (-v: stage progress & diagnostics, -vv: algorithmic metrics, -vvv: deep debug traces)
    #[arg(short, long, action = clap::ArgAction::Count)]
    pub verbose: u8,
}

fn print_repair_report(report: &RepairReport) {
    let mut details = Vec::new();
    if report.vertices_welded > 0 {
        details.push(format!("welded {} vertices", report.vertices_welded));
    }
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
    if report.normals_flipped > 0 {
        details.push(format!("flipped {} normals", report.normals_flipped));
    }
    details.push(format!("final vertices: {}", report.final_vertices));
    details.push(format!("final triangles: {}", report.final_triangles));
    println!("Repair report: {}", details.join(", "));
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
            .with_force(cli.force)
            .with_auto_heal(cli.auto_heal)
            .with_non_interactive(cli.non_interactive)
            .with_verbose(cli.verbose);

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

    if cli.verbose >= 1 {
        println!("Loading mesh from: {}", cli.input.display());
    }

    let mut mesh = load_mesh(&cli.input)?;

    println!(
        "Loaded mesh: {} vertices, {} triangles",
        mesh.vertex_count(),
        mesh.triangle_count()
    );

    if cli.verbose >= 2 {
        if let Some((min, max)) = mesh.bounding_box() {
            println!(
                "Initial bounding box: [{:.2}, {:.2}, {:.2}] to [{:.2}, {:.2}, {:.2}]",
                min[0], min[1], min[2], max[0], max[1], max[2]
            );
        }
    }

    let mut pipeline = RepairPipeline::new(level)
        .with_weld_tolerance(cli.weld_tolerance)
        .with_min_island_faces(cli.min_island_faces);
    if let Some(ref opts) = simplify_opts {
        pipeline = pipeline.with_simplify_options(opts.clone());
    }

    let mut report = if level != RepairLevel::None || simplify_opts.is_some() {
        if cli.verbose >= 1 {
            println!(
                "Applying initial mesh repair (level: {}, weld tolerance: {})...",
                level, cli.weld_tolerance
            );
        }
        let rep = pipeline.apply(&mut mesh);
        print_repair_report(&rep);
        rep
    } else {
        RepairReport {
            initial_vertices: mesh.vertex_count(),
            final_vertices: mesh.vertex_count(),
            initial_triangles: mesh.triangle_count(),
            final_triangles: mesh.triangle_count(),
            ..Default::default()
        }
    };

    let mut health = MeshHealth::analyze(&mesh);
    let can_prompt = !cli.non_interactive && std::io::stdin().is_terminal();
    let mut current_level = level;
    let has_simplified = simplify_opts.is_some();

    while !health.is_watertight {
        if let Some(next_lvl) = current_level.next_level() {
            let should_escalate = if cli.auto_heal {
                true
            } else if cli.non_interactive || !can_prompt {
                false
            } else {
                print!(
                    "Mesh is not manifold ({}). Escalate repair level to '{}'? [y/N]: ",
                    health.defect_description(),
                    next_lvl
                );
                let _ = std::io::stdout().flush();
                let mut line = String::new();
                if std::io::stdin().read_line(&mut line).is_ok() {
                    let trimmed = line.trim().to_lowercase();
                    trimmed == "y" || trimmed == "yes" || trimmed == "o" || trimmed == "oui"
                } else {
                    false
                }
            };

            if should_escalate {
                println!("Escalating repair level to '{}'...", next_lvl);
                let delta = pipeline.escalate_to_level(&mut mesh, next_lvl);
                report.merge(&delta);
                print_repair_report(&delta);
                current_level = next_lvl;
                health = MeshHealth::analyze(&mesh);
                continue;
            } else {
                break;
            }
        } else if !has_simplified {
            let should_simplify = if cli.auto_heal {
                true
            } else if cli.non_interactive || !can_prompt {
                false
            } else {
                print!(
                    "Repair level '{}' reached but mesh is still non-manifold ({}). Attempt QEM mesh simplification (--simplify extra-high)? [y/N]: ",
                    current_level,
                    health.defect_description()
                );
                let _ = std::io::stdout().flush();
                let mut line = String::new();
                if std::io::stdin().read_line(&mut line).is_ok() {
                    let trimmed = line.trim().to_lowercase();
                    trimmed == "y" || trimmed == "yes" || trimmed == "o" || trimmed == "oui"
                } else {
                    false
                }
            };

            if should_simplify {
                println!("Applying QEM mesh simplification (--simplify extra-high)...");
                let default_simp_opts = SimplifyOptions {
                    preset: Some(SimplifyPreset::ExtraHigh),
                    max_error: None,
                    decimate_ratio: None,
                };
                let delta = pipeline.escalate_to_simplify(&mut mesh, &default_simp_opts);
                report.merge(&delta);
                print_repair_report(&delta);
                health = MeshHealth::analyze(&mesh);
                break;
            } else {
                break;
            }
        } else {
            break;
        }
    }

    if !health.is_watertight && current_level != RepairLevel::Ultra {
        eprintln!(
            "Tip: Mesh remains non-manifold. Destructive volumetric reconstruction can be performed explicitly via '--repair ultra'."
        );
    }

    // In all cases, display the state at the end
    if cli.verbose >= 1 {
        println!("{}", health.detailed_block(&mesh));
    } else {
        println!("{}", health.summary_line());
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cli_parsing_options() {
        let args = ["stl23mf", "model.stl", "--auto-heal", "-vv"];
        let cli = Cli::try_parse_from(args).unwrap();
        assert!(cli.auto_heal);
        assert!(!cli.non_interactive);
        assert_eq!(cli.verbose, 2);

        let args2 = ["stl23mf", "model.stl", "--non-interactive", "-v"];
        let cli2 = Cli::try_parse_from(args2).unwrap();
        assert!(!cli2.auto_heal);
        assert!(cli2.non_interactive);
        assert_eq!(cli2.verbose, 1);

        // auto-heal and non-interactive conflict
        let args_conflict = ["stl23mf", "model.stl", "--auto-heal", "--non-interactive"];
        assert!(Cli::try_parse_from(args_conflict).is_err());
    }

    #[test]
    fn test_auto_heal_ladder_excludes_ultra() {
        let mut level = RepairLevel::None;
        let mut visited = Vec::new();
        while let Some(next) = level.next_level() {
            visited.push(next);
            level = next;
        }
        assert_eq!(
            visited,
            vec![
                RepairLevel::Light,
                RepairLevel::Medium,
                RepairLevel::Max,
                RepairLevel::Extra
            ]
        );
        // Ensure Ultra is NEVER in the auto-heal escalation sequence
        assert!(!visited.contains(&RepairLevel::Ultra));
    }
}
