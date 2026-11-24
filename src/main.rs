use std::io::IsTerminal;
use std::process;

use clap::Parser;
use stl23mf::batch::{BatchProcessor, OverwritePrompt, StdinPrompt};
use stl23mf::io::{load_mesh_with_thumbnail, write_3mf_to_file_with_thumbnail};
use stl23mf::thumbnail::{ThumbnailOptions, generate_thumbnail, preview_thumbnail};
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
    let mut prompt = StdinPrompt;
    run_with_prompt(cli, &mut prompt, std::io::stdin().is_terminal())
}

fn run_with_prompt<P: OverwritePrompt>(
    cli: Cli,
    prompt: &mut P,
    stdin_is_tty: bool,
) -> Result<(), Box<dyn std::error::Error>> {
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

        let summary = processor.run(prompt)?;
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
    let can_prompt = !cli.non_interactive && stdin_is_tty;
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
                let msg = format!(
                    "Mesh is not manifold ({}). Escalate repair level to '{}'?",
                    health.defect_description(),
                    next_lvl
                );
                progress.suspend(|| prompt.confirm_escalation(&msg))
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
                let msg = format!(
                    "Repair level '{}' reached but mesh is still non-manifold ({}). Attempt QEM mesh simplification (--simplify extra-high)?",
                    current_level,
                    health.defect_description()
                );
                progress.suspend(|| prompt.confirm_escalation(&msg))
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

    let can_prompt = !cli.non_interactive && stdin_is_tty;
    let thumbnail_data = if cli.no_thumbnail {
        None
    } else if let Some(existing) = existing_thumbnail {
        if cli.regenerate_thumbnail {
            progress.set_stage(4, 5, "Regenerating thumbnail...");
            Some(generate_thumbnail(&mesh, &ThumbnailOptions::default())?)
        } else if cli.non_interactive || cli.auto_heal || !can_prompt {
            Some(existing)
        } else {
            let should_regen = progress.suspend(|| prompt.confirm_generate_thumbnail(true));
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
        let should_gen = progress.suspend(|| prompt.confirm_generate_thumbnail(false));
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

    struct MockMainPrompt {
        overwrite: bool,
        escalate: bool,
        thumb: bool,
        escalation_msgs: Vec<String>,
        thumb_calls: Vec<bool>,
    }

    impl MockMainPrompt {
        fn new(overwrite: bool, escalate: bool, thumb: bool) -> Self {
            Self {
                overwrite,
                escalate,
                thumb,
                escalation_msgs: Vec::new(),
                thumb_calls: Vec::new(),
            }
        }
    }

    impl OverwritePrompt for MockMainPrompt {
        fn confirm_overwrite(&mut self, _path: &std::path::Path) -> bool {
            self.overwrite
        }

        fn confirm_escalation(&mut self, message: &str) -> bool {
            self.escalation_msgs.push(message.to_string());
            self.escalate
        }

        fn confirm_generate_thumbnail(&mut self, is_regeneration: bool) -> bool {
            self.thumb_calls.push(is_regeneration);
            self.thumb
        }
    }

    fn write_cube_with_island_3mf(path: &std::path::Path) {
        let mut mesh = stl23mf::Mesh::new();
        let v0 = mesh.add_vertex(0.0, 0.0, 0.0);
        let v1 = mesh.add_vertex(10.0, 0.0, 0.0);
        let v2 = mesh.add_vertex(10.0, 10.0, 0.0);
        let v3 = mesh.add_vertex(0.0, 10.0, 0.0);
        let v4 = mesh.add_vertex(0.0, 0.0, 10.0);
        let v5 = mesh.add_vertex(10.0, 0.0, 10.0);
        let v6 = mesh.add_vertex(10.0, 10.0, 10.0);
        let v7 = mesh.add_vertex(0.0, 10.0, 10.0);
        mesh.add_triangle(v0, v2, v1);
        mesh.add_triangle(v0, v3, v2);
        mesh.add_triangle(v4, v5, v6);
        mesh.add_triangle(v4, v6, v7);
        mesh.add_triangle(v0, v1, v5);
        mesh.add_triangle(v0, v5, v4);
        mesh.add_triangle(v3, v6, v2);
        mesh.add_triangle(v3, v7, v6);
        mesh.add_triangle(v0, v4, v7);
        mesh.add_triangle(v0, v7, v3);
        mesh.add_triangle(v1, v2, v6);
        mesh.add_triangle(v1, v6, v5);
        let s0 = mesh.add_vertex(50.0, 50.0, 50.0);
        let s1 = mesh.add_vertex(51.0, 50.0, 50.0);
        let s2 = mesh.add_vertex(50.0, 51.0, 50.0);
        mesh.add_triangle(s0, s1, s2);
        write_3mf_to_file_with_thumbnail(path, &mesh, Some(b"OLD_THUMB")).unwrap();
    }

    fn write_fin_cube_3mf(path: &std::path::Path) {
        let mut mesh = stl23mf::Mesh::new();
        let v0 = mesh.add_vertex(0.0, 0.0, 0.0);
        let v1 = mesh.add_vertex(100.0, 0.0, 0.0);
        let v2 = mesh.add_vertex(100.0, 6.0, 0.0);
        let v3 = mesh.add_vertex(0.0, 6.0, 0.0);
        let v4 = mesh.add_vertex(0.0, 0.0, 6.0);
        let v5 = mesh.add_vertex(100.0, 0.0, 6.0);
        let v6 = mesh.add_vertex(100.0, 6.0, 6.0);
        let v7 = mesh.add_vertex(0.0, 6.0, 6.0);
        mesh.add_triangle(v0, v2, v1);
        mesh.add_triangle(v0, v3, v2);
        mesh.add_triangle(v4, v5, v6);
        mesh.add_triangle(v4, v6, v7);
        mesh.add_triangle(v0, v1, v5);
        mesh.add_triangle(v0, v5, v4);
        mesh.add_triangle(v3, v6, v2);
        mesh.add_triangle(v3, v7, v6);
        mesh.add_triangle(v0, v4, v7);
        mesh.add_triangle(v0, v7, v3);
        mesh.add_triangle(v1, v2, v6);
        mesh.add_triangle(v1, v6, v5);
        let tip = mesh.add_vertex(104.0, 3.0, 0.0);
        mesh.add_triangle(v1, tip, v2);
        stl23mf::io::write_3mf_to_file(path, &mesh).unwrap();
    }

    #[test]
    fn test_print_repair_report_all_fields() {
        let progress = ProgressReporter::Silent;
        let report = RepairReport {
            initial_vertices: 100,
            final_vertices: 50,
            vertices_welded: 10,
            initial_triangles: 80,
            final_triangles: 40,
            degenerate_faces_removed: 2,
            duplicate_faces_removed: 3,
            internal_faces_removed: 4,
            holes_capped: 1,
            islands_removed: 5,
            seams_split: 6,
            normals_flipped: 7,
            triangles_simplified: 8,
            triangles_planar_simplified: 9,
        };
        print_repair_report(&progress, &report);
    }

    #[test]
    fn test_run_with_prompt_errors_and_interactive_branches() {
        let dir = tempfile::tempdir().unwrap();
        let mut p_yes = MockMainPrompt::new(true, true, true);

        // 1. Missing input, bad repair level, bad simplify preset
        let cli_missing = Cli::try_parse_from(["stl23mf", "does_not_exist.stl"]).unwrap();
        assert!(run_with_prompt(cli_missing, &mut p_yes, false).is_err());

        let valid_stl = dir.path().join("tri.stl");
        std::fs::write(
            &valid_stl,
            b"solid t\nfacet normal 0 0 1\nouter loop\nvertex 0 0 0\nvertex 1 0 0\nvertex 0 1 0\nendloop\nendfacet\nendsolid\n",
        )
        .unwrap();

        let cli_bad_rep =
            Cli::try_parse_from(["stl23mf", valid_stl.to_str().unwrap(), "--repair", "bad"])
                .unwrap();
        assert!(run_with_prompt(cli_bad_rep, &mut p_yes, false).is_err());

        let cli_bad_simp =
            Cli::try_parse_from(["stl23mf", valid_stl.to_str().unwrap(), "--simplify", "bad"])
                .unwrap();
        assert!(run_with_prompt(cli_bad_simp, &mut p_yes, false).is_err());

        // 2. Interactive escalation accepted on cube + island 3MF + thumbnail regenerated
        let island_3mf = dir.path().join("island.3mf");
        let island_out = dir.path().join("island_out.3mf");
        write_cube_with_island_3mf(&island_3mf);
        let cli_esc_yes = Cli::try_parse_from([
            "stl23mf",
            island_3mf.to_str().unwrap(),
            "-o",
            island_out.to_str().unwrap(),
            "-vv",
        ])
        .unwrap();
        run_with_prompt(cli_esc_yes, &mut p_yes, true).unwrap();
        assert!(!p_yes.escalation_msgs.is_empty());
        assert_eq!(p_yes.thumb_calls, vec![true]);
        let (healed_mesh, regen_thumb) =
            stl23mf::io::read_3mf_from_file_with_thumbnail(&island_out).unwrap();
        assert_eq!(healed_mesh.triangle_count(), 12);
        assert!(regen_thumb.unwrap().starts_with(b"\x89PNG\r\n\x1a\n"));

        // 3. Interactive escalation declined + existing thumbnail preserved + STL thumbnail declined
        let mut p_no = MockMainPrompt::new(false, false, false);
        let island_out_no = dir.path().join("island_no.3mf");
        let cli_esc_no = Cli::try_parse_from([
            "stl23mf",
            island_3mf.to_str().unwrap(),
            "-o",
            island_out_no.to_str().unwrap(),
        ])
        .unwrap();
        run_with_prompt(cli_esc_no, &mut p_no, true).unwrap();
        let (unhealed_mesh, kept_thumb) =
            stl23mf::io::read_3mf_from_file_with_thumbnail(&island_out_no).unwrap();
        assert_eq!(unhealed_mesh.triangle_count(), 13);
        assert_eq!(kept_thumb.as_deref(), Some(b"OLD_THUMB".as_slice()));

        // STL interactive thumbnail declined -> no thumbnail
        let stl_no_thumb_out = dir.path().join("tri_nothumb.3mf");
        let cli_stl_no_thumb = Cli::try_parse_from([
            "stl23mf",
            valid_stl.to_str().unwrap(),
            "-o",
            stl_no_thumb_out.to_str().unwrap(),
        ])
        .unwrap();
        run_with_prompt(cli_stl_no_thumb, &mut p_no, true).unwrap();
        let (_, no_t) = stl23mf::io::read_3mf_from_file_with_thumbnail(&stl_no_thumb_out).unwrap();
        assert!(no_t.is_none());

        // STL interactive thumbnail accepted + no -o default output path
        let mut p_thumb_yes = MockMainPrompt::new(false, false, true);
        let cli_stl_default_out =
            Cli::try_parse_from(["stl23mf", valid_stl.to_str().unwrap()]).unwrap();
        run_with_prompt(cli_stl_default_out, &mut p_thumb_yes, true).unwrap();
        let (_, has_t) =
            stl23mf::io::read_3mf_from_file_with_thumbnail(dir.path().join("tri.3mf")).unwrap();
        assert!(has_t.unwrap().starts_with(b"\x89PNG\r\n\x1a\n"));

        // 4. Interactive simplify escalation + rollback on non-closable fin bar
        let fin_3mf = dir.path().join("fin_bar.3mf");
        write_fin_cube_3mf(&fin_3mf);
        let mut p_simp = MockMainPrompt::new(true, true, false);
        let fin_out = dir.path().join("fin_bar_out.3mf");
        let cli_fin = Cli::try_parse_from([
            "stl23mf",
            fin_3mf.to_str().unwrap(),
            "-o",
            fin_out.to_str().unwrap(),
            "-v",
        ])
        .unwrap();
        run_with_prompt(cli_fin, &mut p_simp, true).unwrap();
        assert!(p_simp.escalation_msgs.iter().any(|m| m.contains("QEM")));

        // 5. --repair none, --repair ultra, and batch error propagation
        let ultra_out = dir.path().join("fin_ultra_out.3mf");
        let cli_ultra = Cli::try_parse_from([
            "stl23mf",
            fin_3mf.to_str().unwrap(),
            "-o",
            ultra_out.to_str().unwrap(),
            "--repair",
            "ultra",
            "--non-interactive",
            "--no-thumbnail",
        ])
        .unwrap();
        run_with_prompt(cli_ultra, &mut p_no, false).unwrap();
        let ultra_mesh = stl23mf::io::read_3mf_from_file(&ultra_out).unwrap();
        assert!(MeshHealth::analyze(&ultra_mesh).is_watertight);
        let out_none = dir.path().join("none.3mf");
        let cli_none = Cli::try_parse_from([
            "stl23mf",
            valid_stl.to_str().unwrap(),
            "-o",
            out_none.to_str().unwrap(),
            "--repair",
            "none",
            "--no-thumbnail",
        ])
        .unwrap();
        run_with_prompt(cli_none, &mut p_no, false).unwrap();

        let batch_err_dir = dir.path().join("bad_batch");
        std::fs::create_dir_all(&batch_err_dir).unwrap();
        let mut bad_stl = vec![0u8; 80];
        bad_stl.extend_from_slice(&50u32.to_le_bytes());
        std::fs::write(batch_err_dir.join("corrupt.stl"), bad_stl).unwrap();
        let cli_batch_err = Cli::try_parse_from([
            "stl23mf",
            batch_err_dir.to_str().unwrap(),
            "--non-interactive",
        ])
        .unwrap();
        assert!(run_with_prompt(cli_batch_err, &mut p_no, false).is_err());
    }
}
