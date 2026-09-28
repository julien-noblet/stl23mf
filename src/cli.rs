use clap::Parser;
use std::path::PathBuf;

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

    /// Simplify coplanar facets without edge collapse on boundaries or features
    #[arg(long)]
    pub simplify_planar: bool,

    /// Maximum normal angular deviation (in degrees) for coplanar facet decimation
    #[arg(long, default_value_t = 0.5, value_name = "DEGREES")]
    pub planar_angle: f32,

    /// Automatically escalate repair levels without prompting if mesh is not manifold (escalates up to extra and simplify)
    #[arg(long, conflicts_with = "non_interactive")]
    pub auto_heal: bool,

    /// Disable interactive prompts and keep the requested repair level without escalation
    #[arg(long, conflicts_with = "auto_heal")]
    pub non_interactive: bool,

    /// Preview generated or existing 3MF thumbnail (in terminal or default image viewer)
    #[arg(long)]
    pub preview: bool,

    /// Force regeneration of 3MF thumbnail even if source 3MF already contains one
    #[arg(long, conflicts_with = "no_thumbnail")]
    pub regenerate_thumbnail: bool,

    /// Disable generation and inclusion of thumbnail in exported 3MF
    #[arg(long, conflicts_with = "regenerate_thumbnail")]
    pub no_thumbnail: bool,

    /// Show real-time progress indicators
    #[arg(long, visible_alias = "progression")]
    pub progress: bool,

    /// Increase output verbosity (-v: stage progress & diagnostics, -vv: algorithmic metrics, -vvv: deep debug traces)
    #[arg(short, long, action = clap::ArgAction::Count)]
    pub verbose: u8,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cli_progress_flag() {
        let args = vec!["stl23mf", "input.stl", "--progress"];
        let cli = Cli::try_parse_from(args).expect("Failed to parse --progress");
        assert!(cli.progress);
    }

    #[test]
    fn test_cli_progression_alias_flag() {
        let args = vec!["stl23mf", "input.stl", "--progression"];
        let cli = Cli::try_parse_from(args).expect("Failed to parse --progression");
        assert!(cli.progress);
    }

    #[test]
    fn test_cli_progress_default_disabled() {
        let args = vec!["stl23mf", "input.stl"];
        let cli = Cli::try_parse_from(args).expect("Failed to parse default");
        assert!(!cli.progress);
    }

    #[test]
    fn test_cli_simplify_planar_flags() {
        let args = vec!["stl23mf", "input.stl", "--simplify-planar"];
        let cli = Cli::try_parse_from(args).expect("Failed to parse --simplify-planar");
        assert!(cli.simplify_planar);
        assert!((cli.planar_angle - 0.5).abs() < f32::EPSILON);

        let args2 = vec![
            "stl23mf",
            "input.stl",
            "--simplify-planar",
            "--planar-angle",
            "1.2",
        ];
        let cli2 = Cli::try_parse_from(args2).expect("Failed to parse --planar-angle");
        assert!(cli2.simplify_planar);
        assert!((cli2.planar_angle - 1.2).abs() < 1e-5);
    }
}
