use std::io::{IsTerminal, Write};
use std::process;

use clap::Parser;
use stl23mf::batch::{BatchProcessor, StdinPrompt};
use stl23mf::io::{load_mesh_with_thumbnail, write_3mf_to_file_with_thumbnail};
use stl23mf::thumbnail::{generate_thumbnail, preview_thumbnail, ThumbnailOptions};
use stl23mf::{
    Cli, MeshHealth, ProgressReporter, RepairLevel, RepairPipeline, RepairReport, SimplifyOptions,
    SimplifyPreset,
};

fn print_repair_report(progress: &ProgressReporter, report: &RepairReport) {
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
    if report.triangles_planar_simplified > 0 {
        details.push(format!(
            "planar simplified {} triangles",
            report.triangles_planar_simplified
        ));
    }
    if report.normals_flipped > 0 {
        details.push(format!("flipped {} normals", report.normals_flipped));
    }
    details.push(format!("final vertices: {}", report.final_vertices));
    details.push(format!("final triangles: {}", report.final_triangles));
    progress.println(format!("Repair report: {}", details.join(", ")));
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
            .with_planar_simplification(cli.simplify_planar, cli.planar_angle)
            .with_force(cli.force)
            .with_auto_heal(cli.auto_heal)
            .with_non_interactive(cli.non_interactive)
            .with_thumbnail_options(cli.no_thumbnail, cli.regenerate_thumbnail, cli.preview)
            .with_progress(cli.progress)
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

    let progress = ProgressReporter::new_single(cli.progress);

    if cli.verbose >= 1 {
        progress.println(format!("Loading mesh from: {}", cli.input.display()));
    }

    progress.set_stage(1, 5, "Loading mesh...");
    let (mut mesh, existing_thumbnail) = load_mesh_with_thumbnail(&cli.input)?;

    if progress.is_silent() {
        println!(
            "Loaded mesh: {} vertices, {} triangles",
            mesh.vertex_count(),
            mesh.triangle_count()
        );
    }

    if cli.verbose >= 2 {
        if let Some((min, max)) = mesh.bounding_box() {
            progress.println(format!(
                "Initial bounding box: [{:.2}, {:.2}, {:.2}] to [{:.2}, {:.2}, {:.2}]",
                min[0], min[1], min[2], max[0], max[1], max[2]
            ));
        }
    }

    progress.set_stage(2, 5, "Repairing mesh...");

    let mut pipeline = RepairPipeline::new(level)
        .with_weld_tolerance(cli.weld_tolerance)
        .with_min_island_faces(cli.min_island_faces)
        .with_planar_simplification(cli.simplify_planar, cli.planar_angle);
    if let Some(ref opts) = simplify_opts {
        pipeline = pipeline.with_simplify_options(opts.clone());
    }

    let mut report = if level != RepairLevel::None || simplify_opts.is_some() || cli.simplify_planar
    {
        if cli.verbose >= 1 {
            progress.println(format!(
                "Applying initial mesh repair (level: {}, weld tolerance: {})...",
                level, cli.weld_tolerance
            ));
        }
        let rep = pipeline.apply(&mut mesh);
        print_repair_report(&progress, &rep);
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

    progress.set_stage(3, 5, "Verifying topology...");
    let mut health = MeshHealth::analyze(&mesh);
    let can_prompt = !cli.non_interactive && std::io::stdin().is_terminal();
    let mut current_level = level;
    let has_simplified = simplify_opts.is_some() || cli.simplify_planar;

    let mut best_mesh = mesh.clone();
    let mut best_health = health.clone();
    let mut best_level_name = current_level.to_string();
    let mut best_level_rank = current_level.rank();
    let mut best_report = report;

    while !health.is_watertight && health.total_edges > 0 && mesh.triangle_count() > 0 {
        if let Some(next_lvl) = current_level.next_level() {
            let should_escalate = if cli.auto_heal {
                true
            } else if cli.non_interactive || !can_prompt {
                false
            } else {
                progress.suspend(|| {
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
                })
            };

            if should_escalate {
                progress.println(format!("Escalating repair level to '{}'...", next_lvl));
                let delta = pipeline.escalate_to_level(&mut mesh, next_lvl);
                report.merge(&delta);
                print_repair_report(&progress, &delta);
                current_level = next_lvl;
                health = MeshHealth::analyze(&mesh);

                let next_rank = next_lvl.rank();
                if health.is_strictly_better(&best_health, next_rank, best_level_rank) {
                    best_mesh = mesh.clone();
                    best_health = health.clone();
                    best_level_name = next_lvl.to_string();
                    best_level_rank = next_rank;
                    best_report = report;
                } else {
                    let msg = format!(
                        "Repair level '{}' (penalty: {}) did not improve upon '{}' (penalty: {}). Rolling back to '{}'.",
                        next_lvl,
                        health.format_penalty(),
                        best_level_name,
                        best_health.format_penalty(),
                        best_level_name
                    );
                    progress.println(msg);
                    mesh = best_mesh.clone();
                    health = best_health.clone();
                    report = best_report;
                }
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
                progress.suspend(|| {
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
                })
            };

            if should_simplify {
                progress.println("Applying QEM mesh simplification (--simplify extra-high)...");
                let default_simp_opts = SimplifyOptions {
                    preset: Some(SimplifyPreset::ExtraHigh),
                    max_error: None,
                    decimate_ratio: None,
                };
                let delta = pipeline.escalate_to_simplify(&mut mesh, &default_simp_opts);
                report.merge(&delta);
                print_repair_report(&progress, &delta);
                health = MeshHealth::analyze(&mesh);
                let simp_rank = 6;
                if health.is_strictly_better(&best_health, simp_rank, best_level_rank) {
                    best_mesh = mesh;
                    best_health = health;
                    best_report = report;
                } else {
                    let msg = format!(
                        "Simplification (penalty: {}) did not improve upon '{}' (penalty: {}). Rolling back to '{}'.",
                        health.format_penalty(),
                        best_level_name,
                        best_health.format_penalty(),
                        best_level_name
                    );
                    progress.println(msg);
                }
                break;
            } else {
                break;
            }
        } else {
            break;
        }
    }

    mesh = best_mesh;
    health = best_health;
    let _ = best_report;

    if !health.is_watertight && current_level != RepairLevel::Ultra && health.total_edges > 0 {
        eprintln!(
            "Tip: Mesh remains non-manifold. Destructive volumetric reconstruction can be performed explicitly via '--repair ultra'."
        );
    }

    // In all cases, display the state at the end
    if cli.verbose >= 1 {
        progress.println(health.detailed_block(&mesh));
    } else if progress.is_silent() {
        println!("{}", health.summary_line());
    }

    let can_prompt = !cli.non_interactive && std::io::stdin().is_terminal();
    let thumbnail_data = if cli.no_thumbnail {
        None
    } else if let Some(existing) = existing_thumbnail {
        if cli.regenerate_thumbnail {
            progress.set_stage(4, 5, "Regenerating thumbnail...");
            Some(generate_thumbnail(&mesh, &ThumbnailOptions::default())?)
        } else if cli.non_interactive || cli.auto_heal || !can_prompt {
            Some(existing)
        } else {
            let should_regen = progress.suspend(|| -> std::io::Result<bool> {
                print!("Source 3MF contains an existing thumbnail. Regenerate new isometric thumbnail? [y/N]: ");
                std::io::stdout().flush()?;
                let mut input = String::new();
                if std::io::stdin().read_line(&mut input).is_ok() {
                    let trimmed = input.trim().to_lowercase();
                    Ok(trimmed == "y" || trimmed == "yes" || trimmed == "o" || trimmed == "oui")
                } else {
                    Ok(false)
                }
            })?;
            if should_regen {
                progress.set_stage(4, 5, "Regenerating thumbnail...");
                Some(generate_thumbnail(&mesh, &ThumbnailOptions::default())?)
            } else {
                Some(existing)
            }
        }
    } else if cli.non_interactive || cli.auto_heal || !can_prompt {
        progress.set_stage(4, 5, "Generating thumbnail...");
        Some(generate_thumbnail(&mesh, &ThumbnailOptions::default())?)
    } else {
        let should_gen = progress.suspend(|| -> std::io::Result<bool> {
            print!("Generate 3MF preview thumbnail? [Y/n]: ");
            std::io::stdout().flush()?;
            let mut input = String::new();
            if std::io::stdin().read_line(&mut input).is_ok() {
                let trimmed = input.trim().to_lowercase();
                Ok(trimmed.is_empty()
                    || trimmed == "y"
                    || trimmed == "yes"
                    || trimmed == "o"
                    || trimmed == "oui")
            } else {
                Ok(true)
            }
        })?;
        if should_gen {
            progress.set_stage(4, 5, "Generating thumbnail...");
            Some(generate_thumbnail(&mesh, &ThumbnailOptions::default())?)
        } else {
            None
        }
    };

    if cli.preview {
        if let Some(ref thumb) = thumbnail_data {
            let _ = preview_thumbnail(thumb);
        } else {
            let temp_thumb = generate_thumbnail(&mesh, &ThumbnailOptions::default())?;
            let _ = preview_thumbnail(&temp_thumb);
        }
    }

    progress.set_stage(5, 5, "Writing 3MF package...");
    write_3mf_to_file_with_thumbnail(&output_path, &mesh, thumbnail_data.as_deref())?;
    progress.finish_single();

    if progress.is_silent() {
        println!("Writing 3MF to: {}", output_path.display());
    }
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

    #[test]
    fn test_cli_parsing_thumbnail_options() {
        let args = [
            "stl23mf",
            "model.stl",
            "--preview",
            "--regenerate-thumbnail",
        ];
        let cli = Cli::try_parse_from(args).unwrap();
        assert!(cli.preview);
        assert!(cli.regenerate_thumbnail);
        assert!(!cli.no_thumbnail);

        let args_no_thumb = ["stl23mf", "model.stl", "--no-thumbnail"];
        let cli_no_thumb = Cli::try_parse_from(args_no_thumb).unwrap();
        assert!(cli_no_thumb.no_thumbnail);
        assert!(!cli_no_thumb.regenerate_thumbnail);

        // regenerate-thumbnail and no-thumbnail conflict
        let args_conflict = [
            "stl23mf",
            "model.stl",
            "--regenerate-thumbnail",
            "--no-thumbnail",
        ];
        assert!(Cli::try_parse_from(args_conflict).is_err());
    }
}
