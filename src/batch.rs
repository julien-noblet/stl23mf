use std::path::PathBuf;

/// Detected file type for an input entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileType {
    Stl,
    ThreeMf,
    Other(String),
}

impl std::fmt::Display for FileType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FileType::Stl => write!(f, "STL"),
            FileType::ThreeMf => write!(f, "3MF"),
            FileType::Other(ext) if ext.is_empty() => write!(f, "Unknown"),
            FileType::Other(ext) => write!(f, "{}", ext.to_uppercase()),
        }
    }
}

/// Action taken on a file during batch processing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BatchAction {
    Converted,
    Repaired,
    Copied,
    Skipped,
    Failed,
}

impl std::fmt::Display for BatchAction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BatchAction::Converted => write!(f, "Converted"),
            BatchAction::Repaired => write!(f, "Repaired"),
            BatchAction::Copied => write!(f, "Copied"),
            BatchAction::Skipped => write!(f, "Skipped"),
            BatchAction::Failed => write!(f, "Failed"),
        }
    }
}

/// Outcome status of an item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BatchStatus {
    Success,
    Skipped,
    Error(String),
}

/// Report entry for an individual item in a batch operation.
#[derive(Debug, Clone)]
pub struct BatchItemReport {
    pub relative_path: PathBuf,
    pub file_type: FileType,
    pub action: BatchAction,
    pub status: BatchStatus,
    pub source_size: Option<u64>,
    pub target_size: Option<u64>,
    pub details: String,
}

impl BatchItemReport {
    pub fn new(
        relative_path: PathBuf,
        file_type: FileType,
        action: BatchAction,
        status: BatchStatus,
    ) -> Self {
        Self {
            relative_path,
            file_type,
            action,
            status,
            source_size: None,
            target_size: None,
            details: String::new(),
        }
    }
}

/// Aggregated summary of batch execution.
#[derive(Debug, Default, Clone)]
pub struct BatchSummary {
    pub items: Vec<BatchItemReport>,
}

impl BatchSummary {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn add(&mut self, item: BatchItemReport) {
        self.items.push(item);
    }

    pub fn total_files(&self) -> usize {
        self.items.len()
    }

    pub fn total_success(&self) -> usize {
        self.items
            .iter()
            .filter(|i| matches!(i.status, BatchStatus::Success))
            .count()
    }

    pub fn total_copied(&self) -> usize {
        self.items
            .iter()
            .filter(|i| i.action == BatchAction::Copied)
            .count()
    }

    pub fn total_skipped(&self) -> usize {
        self.items
            .iter()
            .filter(|i| i.action == BatchAction::Skipped)
            .count()
    }

    pub fn total_errors(&self) -> usize {
        self.items
            .iter()
            .filter(|i| matches!(i.status, BatchStatus::Error(_)))
            .count()
    }

    /// Renders a formatted terminal table of all processed items using `comfy-table`.
    pub fn render_table(&self) -> String {
        use comfy_table::{Cell, Color, Table};

        let mut table = Table::new();
        table.set_header(vec![
            Cell::new("File").fg(Color::Cyan),
            Cell::new("Type").fg(Color::Cyan),
            Cell::new("Action").fg(Color::Cyan),
            Cell::new("Size").fg(Color::Cyan),
            Cell::new("Details").fg(Color::Cyan),
        ]);

        for item in &self.items {
            let action_cell = match item.action {
                BatchAction::Converted => Cell::new("Converted").fg(Color::Green),
                BatchAction::Repaired => Cell::new("Repaired").fg(Color::Green),
                BatchAction::Copied => Cell::new("Copied").fg(Color::Blue),
                BatchAction::Skipped => Cell::new("Skipped").fg(Color::Yellow),
                BatchAction::Failed => Cell::new("Failed").fg(Color::Red),
            };

            let size_str = format_size_change(item.source_size, item.target_size);

            table.add_row(vec![
                Cell::new(item.relative_path.display().to_string()),
                Cell::new(item.file_type.to_string()),
                action_cell,
                Cell::new(size_str),
                Cell::new(&item.details),
            ]);
        }

        table.to_string()
    }

    /// Renders a single-line summary of totals.
    pub fn render_summary_line(&self) -> String {
        format!(
            "Summary: {} files scanned | {} successful | {} copied | {} skipped | {} error(s)",
            self.total_files(),
            self.total_success(),
            self.total_copied(),
            self.total_skipped(),
            self.total_errors()
        )
    }

    /// Prints the table and summary line to stdout.
    pub fn print(&self) {
        println!("{}", self.render_table());
        println!("{}", self.render_summary_line());
    }
}

/// Formats a byte count into human-readable units (B, KB, MB, GB).
pub fn format_size(bytes: Option<u64>) -> String {
    match bytes {
        None => "-".to_string(),
        Some(b) if b < 1024 => format!("{} B", b),
        Some(b) if b < 1024 * 1024 => format!("{:.1} KB", b as f64 / 1024.0),
        Some(b) if b < 1024 * 1024 * 1024 => format!("{:.1} MB", b as f64 / (1024.0 * 1024.0)),
        Some(b) => format!("{:.2} GB", b as f64 / (1024.0 * 1024.0 * 1024.0)),
    }
}

/// Formats a before -> after size string.
pub fn format_size_change(source: Option<u64>, target: Option<u64>) -> String {
    let src_str = format_size(source);
    let tgt_str = format_size(target);
    if target.is_some() && source != target {
        format!("{} -> {}", src_str, tgt_str)
    } else {
        src_str
    }
}

/// Information about a scanned entry in the directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScannedEntry {
    pub absolute_path: PathBuf,
    pub relative_path: PathBuf,
}

/// Recursively scans a directory for files, ignoring symlinks and optionally skipping an output directory.
pub fn scan_directory<P: AsRef<std::path::Path>>(
    root: P,
    exclude_dir: Option<&std::path::Path>,
) -> std::io::Result<Vec<ScannedEntry>> {
    let root = root.as_ref();
    let _canonical_root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let canonical_exclude = exclude_dir.and_then(|p| p.canonicalize().ok());

    let mut entries = Vec::new();

    for entry in walkdir::WalkDir::new(root).follow_links(false).into_iter() {
        let entry = match entry {
            Ok(e) => e,
            Err(e) => {
                let msg = e.to_string();
                return Err(e
                    .into_io_error()
                    .unwrap_or_else(|| std::io::Error::new(std::io::ErrorKind::Other, msg)));
            }
        };

        // Skip symlinks
        if entry.path_is_symlink() {
            continue;
        }

        if entry.file_type().is_file() {
            let path = entry.path();
            if let Some(ref excl) = canonical_exclude {
                if let Ok(canon_path) = path.canonicalize() {
                    if canon_path.starts_with(excl) {
                        continue;
                    }
                }
            }

            let rel = path.strip_prefix(root).unwrap_or(path).to_path_buf();

            entries.push(ScannedEntry {
                absolute_path: path.to_path_buf(),
                relative_path: rel,
            });
        }
    }

    // Sort entries by relative path for deterministic order
    entries.sort_by(|a, b| a.relative_path.cmp(&b.relative_path));

    Ok(entries)
}

/// Detects the file type of a path based on extension and magic bytes.
pub fn detect_file_type<P: AsRef<std::path::Path>>(path: P) -> FileType {
    use std::io::Read;

    let p = path.as_ref();
    let ext = p
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase());

    match ext.as_deref() {
        Some("stl") => FileType::Stl,
        Some("3mf") => FileType::ThreeMf,
        Some(other) => {
            // Check magic bytes for ZIP/3MF
            if let Ok(mut file) = std::fs::File::open(p) {
                let mut magic = [0u8; 4];
                if let Ok(n) = file.read(&mut magic) {
                    if n >= 4 && &magic == b"PK\x03\x04" {
                        return FileType::ThreeMf;
                    }
                }
            }
            FileType::Other(other.to_string())
        }
        None => {
            if let Ok(mut file) = std::fs::File::open(p) {
                let mut magic = [0u8; 4];
                if let Ok(n) = file.read(&mut magic) {
                    if n >= 4 && &magic == b"PK\x03\x04" {
                        return FileType::ThreeMf;
                    }
                }
            }
            FileType::Other(String::new())
        }
    }
}

/// Computes the target path for a scanned entry based on its type and whether an output directory is specified.
pub fn compute_target_path(
    entry: &ScannedEntry,
    file_type: &FileType,
    output_dir: Option<&std::path::Path>,
) -> Option<PathBuf> {
    match output_dir {
        Some(out) => {
            let rel = &entry.relative_path;
            match file_type {
                FileType::Stl => Some(out.join(rel).with_extension("3mf")),
                FileType::ThreeMf | FileType::Other(_) => Some(out.join(rel)),
            }
        }
        None => match file_type {
            FileType::Stl => Some(entry.absolute_path.with_extension("3mf")),
            FileType::ThreeMf => Some(entry.absolute_path.clone()),
            FileType::Other(_) => None,
        },
    }
}

/// Copies an unhandled non-3D file to the destination path, creating parent directories if needed.
pub fn copy_unhandled_file<P: AsRef<std::path::Path>, Q: AsRef<std::path::Path>>(
    source: P,
    target: Q,
) -> std::io::Result<u64> {
    let source = source.as_ref();
    let target = target.as_ref();

    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent)?;
    }

    std::fs::copy(source, target)
}

/// Trait for prompting user confirmation on overwrite and repair escalation.
pub trait OverwritePrompt {
    fn confirm_overwrite(&mut self, path: &std::path::Path) -> bool;

    fn confirm_escalation(&mut self, message: &str) -> bool {
        use std::io::{self, Write};
        print!("{} [y/N]: ", message);
        let _ = io::stdout().flush();

        let mut input = String::new();
        if io::stdin().read_line(&mut input).is_ok() {
            let trimmed = input.trim().to_lowercase();
            trimmed == "y" || trimmed == "yes" || trimmed == "o" || trimmed == "oui"
        } else {
            false
        }
    }

    fn confirm_generate_thumbnail(&mut self, is_regeneration: bool) -> bool {
        use std::io::{self, Write};
        if is_regeneration {
            print!(
                "Source 3MF contains an existing thumbnail. Regenerate new isometric thumbnail? [y/N]: "
            );
            let _ = io::stdout().flush();
            let mut input = String::new();
            if io::stdin().read_line(&mut input).is_ok() {
                let trimmed = input.trim().to_lowercase();
                trimmed == "y" || trimmed == "yes" || trimmed == "o" || trimmed == "oui"
            } else {
                false
            }
        } else {
            print!("Generate 3MF preview thumbnail? [Y/n]: ");
            let _ = io::stdout().flush();
            let mut input = String::new();
            if io::stdin().read_line(&mut input).is_ok() {
                let trimmed = input.trim().to_lowercase();
                trimmed.is_empty()
                    || trimmed == "y"
                    || trimmed == "yes"
                    || trimmed == "o"
                    || trimmed == "oui"
            } else {
                true
            }
        }
    }
}

/// Standard interactive prompt reading from stdin.
pub struct StdinPrompt;

impl OverwritePrompt for StdinPrompt {
    fn confirm_overwrite(&mut self, path: &std::path::Path) -> bool {
        use std::io::{self, Write};
        print!(
            "Target file already exists: {}. Overwrite? [y/N]: ",
            path.display()
        );
        let _ = io::stdout().flush();

        let mut input = String::new();
        if io::stdin().read_line(&mut input).is_ok() {
            let trimmed = input.trim().to_lowercase();
            trimmed == "y" || trimmed == "yes" || trimmed == "o" || trimmed == "oui"
        } else {
            false
        }
    }
}

/// Constant prompt implementation for testing or scripting.
pub struct AlwaysPrompt(pub bool);

impl OverwritePrompt for AlwaysPrompt {
    fn confirm_overwrite(&mut self, _path: &std::path::Path) -> bool {
        self.0
    }

    fn confirm_escalation(&mut self, _message: &str) -> bool {
        self.0
    }

    fn confirm_generate_thumbnail(&mut self, _is_regeneration: bool) -> bool {
        self.0
    }
}

/// Determines whether a target file should be written, taking `--force` and prompts into account.
pub fn should_write_target<P: OverwritePrompt>(
    target_path: &std::path::Path,
    force: bool,
    prompt: &mut P,
) -> bool {
    if !target_path.exists() {
        return true;
    }
    if force {
        return true;
    }
    prompt.confirm_overwrite(target_path)
}

/// Orchestrates batch conversion and repair across directories.
pub struct BatchProcessor {
    pub input_dir: PathBuf,
    pub output_dir: Option<PathBuf>,
    pub repair_level: crate::RepairLevel,
    pub weld_tolerance: f32,
    pub min_island_faces: usize,
    pub simplify_options: Option<crate::SimplifyOptions>,
    pub planar_simplification: Option<f32>,
    pub force: bool,
    pub auto_heal: bool,
    pub non_interactive: bool,
    pub verbose: u8,
    pub no_thumbnail: bool,
    pub regenerate_thumbnail: bool,
    pub preview: bool,
    pub progress: bool,
}

impl BatchProcessor {
    pub fn new(input_dir: PathBuf) -> Self {
        Self {
            input_dir,
            output_dir: None,
            repair_level: crate::RepairLevel::Light,
            weld_tolerance: 1e-4,
            min_island_faces: 4,
            simplify_options: None,
            planar_simplification: None,
            force: false,
            auto_heal: false,
            non_interactive: false,
            verbose: 0,
            no_thumbnail: false,
            regenerate_thumbnail: false,
            preview: false,
            progress: false,
        }
    }

    pub fn with_output_dir(mut self, output_dir: Option<PathBuf>) -> Self {
        self.output_dir = output_dir;
        self
    }

    pub fn with_repair(mut self, level: crate::RepairLevel, weld_tolerance: f32) -> Self {
        self.repair_level = level;
        self.weld_tolerance = weld_tolerance;
        self
    }

    pub fn with_min_island_faces(mut self, min: usize) -> Self {
        self.min_island_faces = min;
        self
    }

    pub fn with_simplify_options(mut self, options: Option<crate::SimplifyOptions>) -> Self {
        self.simplify_options = options;
        self
    }

    pub fn with_planar_simplification(mut self, enabled: bool, angle_tolerance: f32) -> Self {
        if enabled {
            self.planar_simplification = Some(angle_tolerance);
        } else {
            self.planar_simplification = None;
        }
        self
    }

    pub fn with_force(mut self, force: bool) -> Self {
        self.force = force;
        self
    }

    pub fn with_auto_heal(mut self, auto_heal: bool) -> Self {
        self.auto_heal = auto_heal;
        self
    }

    pub fn with_non_interactive(mut self, non_interactive: bool) -> Self {
        self.non_interactive = non_interactive;
        self
    }

    pub fn with_verbose(mut self, verbose: u8) -> Self {
        self.verbose = verbose;
        self
    }

    pub fn with_thumbnail_options(
        mut self,
        no_thumbnail: bool,
        regenerate_thumbnail: bool,
        preview: bool,
    ) -> Self {
        self.no_thumbnail = no_thumbnail;
        self.regenerate_thumbnail = regenerate_thumbnail;
        self.preview = preview;
        self
    }

    pub fn with_progress(mut self, progress: bool) -> Self {
        self.progress = progress;
        self
    }

    pub fn run<P: OverwritePrompt>(&self, prompt: &mut P) -> crate::Result<BatchSummary> {
        use std::io::IsTerminal;
        self.run_with_tty(prompt, std::io::stdin().is_terminal())
    }

    pub(crate) fn run_with_tty<P: OverwritePrompt>(
        &self,
        prompt: &mut P,
        stdin_is_tty: bool,
    ) -> crate::Result<BatchSummary> {
        if !self.input_dir.exists() {
            return Err(crate::Error::Io(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!("Input directory not found: {}", self.input_dir.display()),
            )));
        }
        if !self.input_dir.is_dir() {
            return Err(crate::Error::Io(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                format!(
                    "Input path is not a directory: {}",
                    self.input_dir.display()
                ),
            )));
        }

        if let Some(ref out) = self.output_dir {
            std::fs::create_dir_all(out)?;
        }

        let scanned = scan_directory(&self.input_dir, self.output_dir.as_deref())?;
        let mut summary = BatchSummary::new();

        let progress = crate::ProgressReporter::new_batch(self.progress, scanned.len() as u64);

        for entry in scanned {
            progress.set_stage(
                0,
                5,
                format!("Processing {}", entry.relative_path.display()),
            );
            let file_type = detect_file_type(&entry.absolute_path);
            let source_size = std::fs::metadata(&entry.absolute_path)
                .map(|m| m.len())
                .ok();
            let target_path = compute_target_path(&entry, &file_type, self.output_dir.as_deref());

            match file_type {
                FileType::Other(_) => match target_path {
                    Some(target) => {
                        let should_write =
                            progress.suspend(|| should_write_target(&target, self.force, prompt));
                        if !should_write {
                            summary.add(BatchItemReport {
                                relative_path: entry.relative_path,
                                file_type,
                                action: BatchAction::Skipped,
                                status: BatchStatus::Skipped,
                                source_size,
                                target_size: None,
                                details: "Skipped overwrite".into(),
                            });
                            progress.inc_batch_file();
                            continue;
                        }

                        match copy_unhandled_file(&entry.absolute_path, &target) {
                            Ok(bytes) => {
                                summary.add(BatchItemReport {
                                    relative_path: entry.relative_path,
                                    file_type,
                                    action: BatchAction::Copied,
                                    status: BatchStatus::Success,
                                    source_size,
                                    target_size: Some(bytes),
                                    details: "Copied verbatim".into(),
                                });
                            }
                            Err(e) => {
                                summary.add(BatchItemReport {
                                    relative_path: entry.relative_path,
                                    file_type,
                                    action: BatchAction::Failed,
                                    status: BatchStatus::Error(e.to_string()),
                                    source_size,
                                    target_size: None,
                                    details: format!("Copy error: {}", e),
                                });
                            }
                        }
                        progress.inc_batch_file();
                    }
                    None => {
                        summary.add(BatchItemReport {
                            relative_path: entry.relative_path,
                            file_type,
                            action: BatchAction::Skipped,
                            status: BatchStatus::Skipped,
                            source_size,
                            target_size: None,
                            details: "Untouched (no output directory)".into(),
                        });
                        progress.inc_batch_file();
                    }
                },
                FileType::Stl | FileType::ThreeMf => {
                    let target = match target_path {
                        Some(t) => t,
                        None => {
                            progress.inc_batch_file();
                            continue;
                        }
                    };

                    let should_write =
                        progress.suspend(|| should_write_target(&target, self.force, prompt));
                    if !should_write {
                        summary.add(BatchItemReport {
                            relative_path: entry.relative_path,
                            file_type,
                            action: BatchAction::Skipped,
                            status: BatchStatus::Skipped,
                            source_size,
                            target_size: None,
                            details: "Skipped overwrite".into(),
                        });
                        progress.inc_batch_file();
                        continue;
                    }

                    progress.set_stage(1, 5, format!("Loading {}", entry.relative_path.display()));
                    match crate::io::load_mesh_with_thumbnail(&entry.absolute_path) {
                        Ok((mut mesh, existing_thumbnail)) => {
                            let can_prompt = !self.non_interactive && stdin_is_tty;

                            progress.set_stage(
                                2,
                                5,
                                format!("Repairing {}", entry.relative_path.display()),
                            );
                            let (rep, health) = if self.repair_level != crate::RepairLevel::None
                                || self.simplify_options.is_some()
                                || self.planar_simplification.is_some()
                            {
                                let mut pipeline = crate::RepairPipeline::new(self.repair_level)
                                    .with_weld_tolerance(self.weld_tolerance)
                                    .with_min_island_faces(self.min_island_faces);
                                if let Some(angle) = self.planar_simplification {
                                    pipeline = pipeline.with_planar_simplification(true, angle);
                                }
                                if let Some(ref opts) = self.simplify_options {
                                    pipeline = pipeline.with_simplify_options(opts.clone());
                                }
                                let mut rep = pipeline.apply(&mut mesh);
                                let mut health = crate::MeshHealth::analyze(&mesh);

                                let mut current_lvl = self.repair_level;
                                let mut current_simp = self.simplify_options.clone();

                                let mut best_mesh = mesh.clone();
                                let mut best_health = health.clone();
                                let mut best_level_name = current_lvl.to_string();
                                let mut best_level_rank = current_lvl.rank();
                                let mut best_rep = rep;

                                progress.set_stage(
                                    3,
                                    5,
                                    format!("Topology {}", entry.relative_path.display()),
                                );
                                while !health.is_watertight
                                    && health.total_edges > 0
                                    && mesh.triangle_count() > 0
                                {
                                    if let Some(next_lvl) = current_lvl.next_level() {
                                        let should_escalate = if self.auto_heal {
                                            true
                                        } else if self.non_interactive || !can_prompt {
                                            false
                                        } else {
                                            let msg = format!(
                                                "File '{}': mesh is not manifold ({}). Escalate repair level to '{}'?",
                                                entry.relative_path.display(),
                                                health.defect_description(),
                                                next_lvl
                                            );
                                            progress.suspend(|| prompt.confirm_escalation(&msg))
                                        };

                                        if should_escalate {
                                            if self.verbose >= 1 {
                                                progress.println(format!(
                                                    "[{}] Escalating repair level to '{}'...",
                                                    entry.relative_path.display(),
                                                    next_lvl
                                                ));
                                            }
                                            let delta =
                                                pipeline.escalate_to_level(&mut mesh, next_lvl);
                                            rep.merge(&delta);
                                            current_lvl = next_lvl;
                                            health = crate::MeshHealth::analyze(&mesh);

                                            let next_rank = next_lvl.rank();
                                            if health.is_strictly_better(
                                                &best_health,
                                                next_rank,
                                                best_level_rank,
                                            ) {
                                                best_mesh = mesh.clone();
                                                best_health = health.clone();
                                                best_level_name = next_lvl.to_string();
                                                best_level_rank = next_rank;
                                                best_rep = rep;
                                            } else {
                                                progress.println(format!(
                                                    "[{}] Repair level '{}' (penalty: {}) did not improve upon '{}' (penalty: {}). Rolling back to '{}'.",
                                                    entry.relative_path.display(),
                                                    next_lvl,
                                                    health.format_penalty(),
                                                    best_level_name,
                                                    best_health.format_penalty(),
                                                    best_level_name
                                                ));
                                                mesh = best_mesh.clone();
                                                health = best_health.clone();
                                                rep = best_rep;
                                            }
                                            continue;
                                        } else {
                                            break;
                                        }
                                    } else if current_simp.is_none() {
                                        let should_simplify = if self.auto_heal {
                                            true
                                        } else if self.non_interactive || !can_prompt {
                                            false
                                        } else {
                                            let msg = format!(
                                                "File '{}': repair level '{}' reached but mesh is still non-manifold ({}). Attempt QEM simplification (--simplify extra-high)?",
                                                entry.relative_path.display(),
                                                current_lvl,
                                                health.defect_description()
                                            );
                                            progress.suspend(|| prompt.confirm_escalation(&msg))
                                        };

                                        if should_simplify {
                                            if self.verbose >= 1 {
                                                progress.println(format!(
                                                    "[{}] Applying QEM simplification (--simplify extra-high)...",
                                                    entry.relative_path.display()
                                                ));
                                            }
                                            let default_opts = crate::SimplifyOptions {
                                                preset: Some(crate::SimplifyPreset::ExtraHigh),
                                                max_error: None,
                                                decimate_ratio: None,
                                            };
                                            let delta = pipeline
                                                .escalate_to_simplify(&mut mesh, &default_opts);
                                            rep.merge(&delta);
                                            current_simp = Some(default_opts);
                                            health = crate::MeshHealth::analyze(&mesh);
                                            let simp_rank = 6;
                                            if health.is_strictly_better(
                                                &best_health,
                                                simp_rank,
                                                best_level_rank,
                                            ) {
                                                best_mesh = mesh;
                                                best_health = health;
                                                best_rep = rep;
                                            } else {
                                                progress.println(format!(
                                                    "[{}] Simplification (penalty: {}) did not improve upon '{}' (penalty: {}). Rolling back to '{}'.",
                                                    entry.relative_path.display(),
                                                    health.format_penalty(),
                                                    best_level_name,
                                                    best_health.format_penalty(),
                                                    best_level_name
                                                ));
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
                                rep = best_rep;

                                (Some(rep), health)
                            } else {
                                let health = crate::MeshHealth::analyze(&mesh);
                                (None, health)
                            };

                            let details = if let Some(rep) = rep {
                                let mut parts = vec![
                                    format!(
                                        "{} vert ({} welded)",
                                        rep.final_vertices, rep.vertices_welded
                                    ),
                                    format!(
                                        "{} tri ({} degen rem)",
                                        rep.final_triangles, rep.degenerate_faces_removed
                                    ),
                                ];
                                if rep.islands_removed > 0 {
                                    parts.push(format!("{} islands rem", rep.islands_removed));
                                }
                                if rep.seams_split > 0 {
                                    parts.push(format!("{} seams split", rep.seams_split));
                                }
                                if rep.triangles_simplified > 0 {
                                    parts.push(format!("{} simplified", rep.triangles_simplified));
                                }
                                if rep.triangles_planar_simplified > 0 {
                                    parts.push(format!(
                                        "{} planar simplified",
                                        rep.triangles_planar_simplified
                                    ));
                                }
                                parts.push(format!("{} flipped", rep.normals_flipped));
                                let tag = if health.is_watertight {
                                    "[Manifold]"
                                } else {
                                    "[Non-manifold]"
                                };
                                format!("{} {}", tag, parts.join(", "))
                            } else {
                                let tag = if health.is_watertight {
                                    "[Manifold]"
                                } else {
                                    "[Non-manifold]"
                                };
                                format!(
                                    "{} {} vert, {} tri (no repair)",
                                    tag,
                                    mesh.vertex_count(),
                                    mesh.triangle_count()
                                )
                            };

                            if self.verbose >= 1 {
                                progress.println(format!(
                                    "[{}] {}",
                                    entry.relative_path.display(),
                                    health.summary_line()
                                ));
                            }
                            if self.verbose >= 2 {
                                progress.println(health.detailed_block(&mesh));
                            }

                            if let Some(parent) = target.parent() {
                                if let Err(e) = std::fs::create_dir_all(parent) {
                                    summary.add(BatchItemReport {
                                        relative_path: entry.relative_path,
                                        file_type,
                                        action: BatchAction::Failed,
                                        status: BatchStatus::Error(e.to_string()),
                                        source_size,
                                        target_size: None,
                                        details: format!("Directory creation error: {}", e),
                                    });
                                    progress.inc_batch_file();
                                    continue;
                                }
                            }

                            progress.set_stage(
                                4,
                                5,
                                format!("Thumbnail {}", entry.relative_path.display()),
                            );
                            let thumbnail_data = if self.no_thumbnail {
                                None
                            } else if let Some(existing) = existing_thumbnail {
                                if self.regenerate_thumbnail {
                                    crate::thumbnail::generate_thumbnail(
                                        &mesh,
                                        &crate::thumbnail::ThumbnailOptions::default(),
                                    )
                                    .ok()
                                } else if self.non_interactive || self.auto_heal || !can_prompt {
                                    Some(existing)
                                } else if progress
                                    .suspend(|| prompt.confirm_generate_thumbnail(true))
                                {
                                    crate::thumbnail::generate_thumbnail(
                                        &mesh,
                                        &crate::thumbnail::ThumbnailOptions::default(),
                                    )
                                    .ok()
                                } else {
                                    Some(existing)
                                }
                            } else if self.non_interactive || self.auto_heal || !can_prompt {
                                crate::thumbnail::generate_thumbnail(
                                    &mesh,
                                    &crate::thumbnail::ThumbnailOptions::default(),
                                )
                                .ok()
                            } else if progress.suspend(|| prompt.confirm_generate_thumbnail(false))
                            {
                                crate::thumbnail::generate_thumbnail(
                                    &mesh,
                                    &crate::thumbnail::ThumbnailOptions::default(),
                                )
                                .ok()
                            } else {
                                None
                            };

                            if self.preview {
                                if let Some(ref thumb) = thumbnail_data {
                                    let _ = crate::thumbnail::preview_thumbnail(thumb);
                                }
                            }

                            progress.set_stage(
                                5,
                                5,
                                format!("Writing {}", entry.relative_path.display()),
                            );
                            match crate::io::write_3mf_to_file_with_thumbnail(
                                &target,
                                &mesh,
                                thumbnail_data.as_deref(),
                            ) {
                                Ok(()) => {
                                    let target_size =
                                        std::fs::metadata(&target).map(|m| m.len()).ok();
                                    let action = if file_type == FileType::Stl {
                                        BatchAction::Converted
                                    } else {
                                        BatchAction::Repaired
                                    };
                                    summary.add(BatchItemReport {
                                        relative_path: entry.relative_path,
                                        file_type,
                                        action,
                                        status: BatchStatus::Success,
                                        source_size,
                                        target_size,
                                        details,
                                    });
                                }
                                Err(e) => {
                                    summary.add(BatchItemReport {
                                        relative_path: entry.relative_path,
                                        file_type,
                                        action: BatchAction::Failed,
                                        status: BatchStatus::Error(e.to_string()),
                                        source_size,
                                        target_size: None,
                                        details: format!("Write error: {}", e),
                                    });
                                }
                            }
                            progress.inc_batch_file();
                        }
                        Err(e) => {
                            summary.add(BatchItemReport {
                                relative_path: entry.relative_path,
                                file_type,
                                action: BatchAction::Failed,
                                status: BatchStatus::Error(e.to_string()),
                                source_size,
                                target_size: None,
                                details: format!("Read error: {}", e),
                            });
                            progress.inc_batch_file();
                        }
                    }
                }
            }
        }

        progress.finish_batch();
        Ok(summary)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_size() {
        assert_eq!(format_size(None), "-");
        assert_eq!(format_size(Some(0)), "0 B");
        assert_eq!(format_size(Some(512)), "512 B");
        assert_eq!(format_size(Some(1024)), "1.0 KB");
        assert_eq!(format_size(Some(1536)), "1.5 KB");
        assert_eq!(format_size(Some(1024 * 1024)), "1.0 MB");
        assert_eq!(format_size(Some(2 * 1024 * 1024 * 1024)), "2.00 GB");
    }

    #[test]
    fn test_format_size_change() {
        assert_eq!(
            format_size_change(Some(1024), Some(2048)),
            "1.0 KB -> 2.0 KB"
        );
        assert_eq!(format_size_change(Some(1024), Some(1024)), "1.0 KB");
        assert_eq!(format_size_change(Some(1024), None), "1.0 KB");
    }

    #[test]
    fn test_batch_summary_counts() {
        let mut summary = BatchSummary::new();
        assert_eq!(summary.total_files(), 0);

        summary.add(BatchItemReport::new(
            PathBuf::from("a.stl"),
            FileType::Stl,
            BatchAction::Converted,
            BatchStatus::Success,
        ));
        summary.add(BatchItemReport::new(
            PathBuf::from("b.txt"),
            FileType::Other("txt".into()),
            BatchAction::Copied,
            BatchStatus::Success,
        ));
        summary.add(BatchItemReport::new(
            PathBuf::from("c.3mf"),
            FileType::ThreeMf,
            BatchAction::Skipped,
            BatchStatus::Skipped,
        ));
        summary.add(BatchItemReport::new(
            PathBuf::from("d.stl"),
            FileType::Stl,
            BatchAction::Failed,
            BatchStatus::Error("Corrupted file".into()),
        ));

        assert_eq!(summary.total_files(), 4);
        assert_eq!(summary.total_success(), 2);
        assert_eq!(summary.total_copied(), 1);
        assert_eq!(summary.total_skipped(), 1);
        assert_eq!(summary.total_errors(), 1);
    }

    #[test]
    fn test_scan_directory_recursive_and_symlinks() {
        use std::fs::{File, create_dir_all};
        use std::io::Write;
        use tempfile::tempdir;

        let dir = tempdir().unwrap();
        let sub = dir.path().join("sub");
        create_dir_all(&sub).unwrap();

        let file1 = dir.path().join("root.stl");
        let file2 = sub.join("child.3mf");
        let file3 = sub.join("doc.txt");

        File::create(&file1)
            .unwrap()
            .write_all(b"dummy stl")
            .unwrap();
        File::create(&file2)
            .unwrap()
            .write_all(b"PK\x03\x04dummy")
            .unwrap();
        File::create(&file3).unwrap().write_all(b"hello").unwrap();

        // Create a symlink to file1
        #[cfg(unix)]
        {
            use std::os::unix::fs::symlink;
            let sym = dir.path().join("symlink.stl");
            let _ = symlink(&file1, &sym);
            let dir_sym = dir.path().join("symlink_dir");
            let _ = symlink(&sub, &dir_sym);
        }

        let entries = scan_directory(dir.path(), None).unwrap();
        // Should find root.stl, sub/child.3mf, sub/doc.txt, but NOT symlink.stl or symlink_dir
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[0].relative_path, PathBuf::from("root.stl"));
        assert_eq!(entries[1].relative_path, PathBuf::from("sub/child.3mf"));
        assert_eq!(entries[2].relative_path, PathBuf::from("sub/doc.txt"));
    }

    #[test]
    fn test_scan_directory_exclude_output() {
        use std::fs::{File, create_dir_all};
        use tempfile::tempdir;

        let dir = tempdir().unwrap();
        let out = dir.path().join("out");
        create_dir_all(&out).unwrap();

        let file1 = dir.path().join("in.stl");
        let file2 = out.join("out.3mf");
        File::create(&file1).unwrap();
        File::create(&file2).unwrap();

        let entries = scan_directory(dir.path(), Some(&out)).unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].relative_path, PathBuf::from("in.stl"));
    }

    #[test]
    fn test_detect_file_type() {
        use std::fs::File;
        use std::io::Write;
        use tempfile::tempdir;

        let dir = tempdir().unwrap();
        let stl_file = dir.path().join("model.stl");
        let mf_file = dir.path().join("model.3mf");
        let txt_file = dir.path().join("readme.TXT");
        let magic_zip = dir.path().join("unknown_ext");

        File::create(&stl_file).unwrap();
        File::create(&mf_file).unwrap();
        File::create(&txt_file).unwrap();
        File::create(&magic_zip)
            .unwrap()
            .write_all(b"PK\x03\x04rest")
            .unwrap();

        assert_eq!(detect_file_type(&stl_file), FileType::Stl);
        assert_eq!(detect_file_type(&mf_file), FileType::ThreeMf);
        assert_eq!(
            detect_file_type(&txt_file),
            FileType::Other("txt".to_string())
        );
        assert_eq!(detect_file_type(&magic_zip), FileType::ThreeMf);
    }

    #[test]
    fn test_compute_target_path() {
        let entry_stl = ScannedEntry {
            absolute_path: PathBuf::from("/in/models/part.stl"),
            relative_path: PathBuf::from("models/part.stl"),
        };
        let entry_mf = ScannedEntry {
            absolute_path: PathBuf::from("/in/models/part.3mf"),
            relative_path: PathBuf::from("models/part.3mf"),
        };
        let entry_txt = ScannedEntry {
            absolute_path: PathBuf::from("/in/docs/readme.txt"),
            relative_path: PathBuf::from("docs/readme.txt"),
        };

        let out = PathBuf::from("/out");

        // With output dir
        assert_eq!(
            compute_target_path(&entry_stl, &FileType::Stl, Some(&out)),
            Some(PathBuf::from("/out/models/part.3mf"))
        );
        assert_eq!(
            compute_target_path(&entry_mf, &FileType::ThreeMf, Some(&out)),
            Some(PathBuf::from("/out/models/part.3mf"))
        );
        assert_eq!(
            compute_target_path(&entry_txt, &FileType::Other("txt".into()), Some(&out)),
            Some(PathBuf::from("/out/docs/readme.txt"))
        );

        // Without output dir (in-place)
        assert_eq!(
            compute_target_path(&entry_stl, &FileType::Stl, None),
            Some(PathBuf::from("/in/models/part.3mf"))
        );
        assert_eq!(
            compute_target_path(&entry_mf, &FileType::ThreeMf, None),
            Some(PathBuf::from("/in/models/part.3mf"))
        );
        assert_eq!(
            compute_target_path(&entry_txt, &FileType::Other("txt".into()), None),
            None
        );
    }

    #[test]
    fn test_copy_unhandled_file_creates_dirs() {
        use std::fs::File;
        use std::io::Write;
        use tempfile::tempdir;

        let src_dir = tempdir().unwrap();
        let dst_dir = tempdir().unwrap();

        let src_file = src_dir.path().join("sub1/sub2/manual.pdf");
        std::fs::create_dir_all(src_file.parent().unwrap()).unwrap();
        File::create(&src_file)
            .unwrap()
            .write_all(b"PDF content")
            .unwrap();

        let dst_file = dst_dir.path().join("sub1/sub2/manual.pdf");
        assert!(!dst_file.exists());

        let bytes = copy_unhandled_file(&src_file, &dst_file).unwrap();
        assert_eq!(bytes, 11);
        assert!(dst_file.exists());
        assert_eq!(std::fs::read(&dst_file).unwrap(), b"PDF content");
    }

    #[test]
    fn test_should_write_target() {
        use std::fs::File;
        use tempfile::tempdir;

        let dir = tempdir().unwrap();
        let target = dir.path().join("target.3mf");

        // Non-existent target -> always writes without prompt
        let mut prompt_no = AlwaysPrompt(false);
        assert!(should_write_target(&target, false, &mut prompt_no));

        // Create target file
        File::create(&target).unwrap();

        // Target exists, force = true -> writes without prompt
        assert!(should_write_target(&target, true, &mut prompt_no));

        // Target exists, force = false, prompt = false -> skips (false)
        assert!(!should_write_target(&target, false, &mut prompt_no));

        // Target exists, force = false, prompt = true -> writes (true)
        let mut prompt_yes = AlwaysPrompt(true);
        assert!(should_write_target(&target, false, &mut prompt_yes));
    }

    #[test]
    fn test_batch_processor_run() {
        use crate::Mesh;
        use crate::io::write_3mf_to_file;
        use std::fs::{File, create_dir_all};
        use std::io::Write;
        use tempfile::tempdir;

        let in_dir = tempdir().unwrap();
        let out_dir = tempdir().unwrap();

        // 1. Valid STL
        let stl_path = in_dir.path().join("model.stl");
        let ascii_stl = b"solid test\nfacet normal 0 0 1\nouter loop\nvertex 0 0 0\nvertex 1 0 0\nvertex 0 1 0\nendloop\nendfacet\nendsolid test\n";
        File::create(&stl_path)
            .unwrap()
            .write_all(ascii_stl)
            .unwrap();

        // 2. Valid 3MF in subfolder
        let sub = in_dir.path().join("nested");
        create_dir_all(&sub).unwrap();
        let mf_path = sub.join("nested_model.3mf");
        let mut mesh = Mesh::new();
        let v1 = mesh.add_vertex(0.0, 0.0, 0.0);
        let v2 = mesh.add_vertex(1.0, 0.0, 0.0);
        let v3 = mesh.add_vertex(0.0, 1.0, 0.0);
        mesh.add_triangle(v1, v2, v3);
        write_3mf_to_file(&mf_path, &mesh).unwrap();

        // 3. Unhandled non-3D file
        let txt_path = sub.join("info.txt");
        File::create(&txt_path)
            .unwrap()
            .write_all(b"Asset details")
            .unwrap();

        // 4. Corrupted file with .stl extension (declares 100 triangles but has no triangle data)
        let bad_stl = in_dir.path().join("bad.stl");
        let mut bad_data = vec![0u8; 80];
        bad_data.extend_from_slice(&100u32.to_le_bytes());
        File::create(&bad_stl)
            .unwrap()
            .write_all(&bad_data)
            .unwrap();

        let mut prompt = AlwaysPrompt(false);
        let processor = BatchProcessor::new(in_dir.path().to_path_buf())
            .with_output_dir(Some(out_dir.path().to_path_buf()))
            .with_force(false);

        let summary = processor.run(&mut prompt).unwrap();

        assert_eq!(summary.total_files(), 4);
        assert_eq!(summary.total_success(), 3); // stl converted, 3mf repaired, txt copied
        assert_eq!(summary.total_errors(), 1); // bad.stl failed

        // Check output directory contents
        assert!(out_dir.path().join("model.3mf").exists());
        assert!(out_dir.path().join("nested/nested_model.3mf").exists());
        assert!(out_dir.path().join("nested/info.txt").exists());
        assert_eq!(
            std::fs::read(out_dir.path().join("nested/info.txt")).unwrap(),
            b"Asset details"
        );
    }

    #[test]
    fn test_render_table_and_summary_line() {
        let mut summary = BatchSummary::new();
        summary.add(BatchItemReport {
            relative_path: PathBuf::from("models/bracket.stl"),
            file_type: FileType::Stl,
            action: BatchAction::Converted,
            status: BatchStatus::Success,
            source_size: Some(1024 * 1024),
            target_size: Some(512 * 1024),
            details: "100 vert, 50 tri".into(),
        });

        let table_str = summary.render_table();
        assert!(table_str.contains("File"));
        assert!(table_str.contains("models/bracket.stl"));
        assert!(table_str.contains("STL"));
        assert!(table_str.contains("Converted"));
        assert!(table_str.contains("1.0 MB -> 512.0 KB"));

        let line = summary.render_summary_line();
        assert!(
            line.contains("1 files scanned | 1 successful | 0 copied | 0 skipped | 0 error(s)")
        );
    }

    #[test]
    fn test_batch_processor_auto_heal() {
        use crate::Mesh;
        use crate::io::write_3mf_to_file;
        use tempfile::tempdir;

        let in_dir = tempdir().unwrap();
        let out_dir = tempdir().unwrap();

        // Create a mesh with a closed cube plus an isolated stray triangle (orphan island)
        let mf_path = in_dir.path().join("cube_island.3mf");
        let mut mesh = Mesh::new();
        let v000 = mesh.add_vertex(0.0, 0.0, 0.0);
        let v100 = mesh.add_vertex(10.0, 0.0, 0.0);
        let v110 = mesh.add_vertex(10.0, 10.0, 0.0);
        let v010 = mesh.add_vertex(0.0, 10.0, 0.0);
        let v001 = mesh.add_vertex(0.0, 0.0, 10.0);
        let v101 = mesh.add_vertex(10.0, 0.0, 10.0);
        let v111 = mesh.add_vertex(10.0, 10.0, 10.0);
        let v011 = mesh.add_vertex(0.0, 10.0, 10.0);

        mesh.add_triangle(v000, v100, v110);
        mesh.add_triangle(v000, v110, v010);
        mesh.add_triangle(v001, v111, v101);
        mesh.add_triangle(v001, v011, v111);
        mesh.add_triangle(v000, v101, v100);
        mesh.add_triangle(v000, v001, v101);
        mesh.add_triangle(v010, v110, v111);
        mesh.add_triangle(v010, v111, v011);
        mesh.add_triangle(v000, v010, v011);
        mesh.add_triangle(v000, v011, v001);
        mesh.add_triangle(v100, v101, v111);
        mesh.add_triangle(v100, v111, v110);

        // Stray island
        let s0 = mesh.add_vertex(50.0, 50.0, 50.0);
        let s1 = mesh.add_vertex(51.0, 50.0, 50.0);
        let s2 = mesh.add_vertex(50.0, 51.0, 50.0);
        mesh.add_triangle(s0, s1, s2);

        write_3mf_to_file(&mf_path, &mesh).unwrap();

        let mut prompt = AlwaysPrompt(false);
        // With auto_heal enabled, starting at light repair should automatically escalate to medium and heal the island
        let processor = BatchProcessor::new(in_dir.path().to_path_buf())
            .with_output_dir(Some(out_dir.path().to_path_buf()))
            .with_repair(crate::RepairLevel::Light, 1e-4)
            .with_auto_heal(true);

        let summary = processor.run(&mut prompt).unwrap();
        assert_eq!(summary.total_files(), 1);
        assert_eq!(summary.total_success(), 1);

        let item = &summary.items[0];
        assert!(item.details.contains("[Manifold]"));
    }

    #[test]
    fn test_batch_processor_auto_heal_does_not_escalate_to_ultra() {
        use crate::Mesh;
        use crate::io::write_3mf_to_file;
        use tempfile::tempdir;

        let in_dir = tempdir().unwrap();
        let out_dir = tempdir().unwrap();

        // Create a solid cube plus an attached open fin (cannot be closed by topological capping)
        let mf_path = in_dir.path().join("cube_with_fin.3mf");
        let mut mesh = Mesh::new();
        let v000 = mesh.add_vertex(0.0, 0.0, 0.0);
        let v100 = mesh.add_vertex(10.0, 0.0, 0.0);
        let v110 = mesh.add_vertex(10.0, 10.0, 0.0);
        let v010 = mesh.add_vertex(0.0, 10.0, 0.0);
        let v001 = mesh.add_vertex(0.0, 0.0, 10.0);
        let v101 = mesh.add_vertex(10.0, 0.0, 10.0);
        let v111 = mesh.add_vertex(10.0, 10.0, 10.0);
        let v011 = mesh.add_vertex(0.0, 10.0, 10.0);

        mesh.add_triangle(v000, v100, v110);
        mesh.add_triangle(v000, v110, v010);
        mesh.add_triangle(v001, v111, v101);
        mesh.add_triangle(v001, v011, v111);
        mesh.add_triangle(v000, v101, v100);
        mesh.add_triangle(v000, v001, v101);
        mesh.add_triangle(v010, v110, v111);
        mesh.add_triangle(v010, v111, v011);
        mesh.add_triangle(v000, v010, v011);
        mesh.add_triangle(v000, v011, v001);
        mesh.add_triangle(v100, v101, v111);
        mesh.add_triangle(v100, v111, v110);

        // Attached fin along edge (v100, v110)
        let fin_tip = mesh.add_vertex(20.0, 5.0, 0.0);
        mesh.add_triangle(v100, fin_tip, v110);

        write_3mf_to_file(&mf_path, &mesh).unwrap();

        let mut prompt = AlwaysPrompt(false);
        let processor = BatchProcessor::new(in_dir.path().to_path_buf())
            .with_output_dir(Some(out_dir.path().to_path_buf()))
            .with_repair(crate::RepairLevel::Light, 1e-4)
            .with_auto_heal(true);

        let summary = processor.run(&mut prompt).unwrap();
        assert_eq!(summary.total_files(), 1);
        let item = &summary.items[0];
        // The mesh should remain non-manifold and NOT be replaced by an Ultra volumetric manifold
        assert!(item.details.contains("[Non-manifold]"));
        let out_mesh =
            crate::io::read_3mf_from_file(out_dir.path().join("cube_with_fin.3mf")).unwrap();
        assert_eq!(out_mesh.triangle_count(), 13);
    }

    #[test]
    fn test_batch_processor_with_progress() {
        use crate::Mesh;
        use crate::io::write_3mf_to_file;
        use tempfile::tempdir;

        let in_dir = tempdir().unwrap();
        let out_dir = tempdir().unwrap();

        let mf_path = in_dir.path().join("model.3mf");
        let mut mesh = Mesh::new();
        let v0 = mesh.add_vertex(0.0, 0.0, 0.0);
        let v1 = mesh.add_vertex(1.0, 0.0, 0.0);
        let v2 = mesh.add_vertex(0.0, 1.0, 0.0);
        mesh.add_triangle(v0, v1, v2);
        write_3mf_to_file(&mf_path, &mesh).unwrap();

        let mut prompt = AlwaysPrompt(false);
        let processor = BatchProcessor::new(in_dir.path().to_path_buf())
            .with_output_dir(Some(out_dir.path().to_path_buf()))
            .with_progress(true);

        let summary = processor.run(&mut prompt).unwrap();
        assert_eq!(summary.total_files(), 1);
        assert_eq!(summary.total_success(), 1);
    }

    struct MockBatchPrompt {
        overwrite: bool,
        escalate: bool,
        thumb: bool,
        escalations: Vec<String>,
        thumb_calls: Vec<bool>,
    }

    impl OverwritePrompt for MockBatchPrompt {
        fn confirm_overwrite(&mut self, _path: &std::path::Path) -> bool {
            self.overwrite
        }

        fn confirm_escalation(&mut self, message: &str) -> bool {
            self.escalations.push(message.to_string());
            self.escalate
        }

        fn confirm_generate_thumbnail(&mut self, is_regeneration: bool) -> bool {
            self.thumb_calls.push(is_regeneration);
            self.thumb
        }
    }

    #[test]
    fn test_batch_input_validation_display_and_detect_edge_cases() {
        use std::io::Write;
        use tempfile::tempdir;

        assert_eq!(FileType::Stl.to_string(), "STL");
        assert_eq!(FileType::ThreeMf.to_string(), "3MF");
        assert_eq!(FileType::Other(String::new()).to_string(), "Unknown");
        assert_eq!(FileType::Other("pdf".into()).to_string(), "PDF");

        assert_eq!(BatchAction::Converted.to_string(), "Converted");
        assert_eq!(BatchAction::Repaired.to_string(), "Repaired");
        assert_eq!(BatchAction::Copied.to_string(), "Copied");
        assert_eq!(BatchAction::Skipped.to_string(), "Skipped");
        assert_eq!(BatchAction::Failed.to_string(), "Failed");

        let dir = tempdir().unwrap();
        let bin_zip = dir.path().join("archive.bin");
        std::fs::File::create(&bin_zip)
            .unwrap()
            .write_all(b"PK\x03\x04payload")
            .unwrap();
        assert_eq!(detect_file_type(&bin_zip), FileType::ThreeMf);

        let extless_txt = dir.path().join("README");
        std::fs::File::create(&extless_txt)
            .unwrap()
            .write_all(b"plain text")
            .unwrap();
        assert_eq!(
            detect_file_type(&extless_txt),
            FileType::Other(String::new())
        );

        let mut prompt = AlwaysPrompt(false);
        let missing = BatchProcessor::new(dir.path().join("nope"));
        assert!(missing.run(&mut prompt).is_err());

        let file_as_dir = BatchProcessor::new(extless_txt);
        assert!(file_as_dir.run(&mut prompt).is_err());
    }

    #[test]
    fn test_batch_inplace_skip_and_overwrite_and_nested_output() {
        use crate::io::{read_3mf_from_file, write_3mf_to_file};
        use crate::test_helpers::make_cube;
        use tempfile::tempdir;

        let in_dir = tempdir().unwrap();
        let mf_path = in_dir.path().join("part.3mf");
        write_3mf_to_file(&mf_path, &make_cube([0.0, 0.0, 0.0], 2.0)).unwrap();
        let txt_path = in_dir.path().join("notes.txt");
        std::fs::write(&txt_path, b"notes").unwrap();

        // In-place overwrite declined -> 3mf skipped, txt untouched skipped
        let mut deny = AlwaysPrompt(false);
        let sum_skip = BatchProcessor::new(in_dir.path().to_path_buf())
            .run_with_tty(&mut deny, false)
            .unwrap();
        assert_eq!(sum_skip.total_files(), 2);
        assert_eq!(sum_skip.total_skipped(), 2);

        // Nested output dir inside input_dir + existing target txt declined
        let nested_out = in_dir.path().join("out");
        std::fs::create_dir_all(&nested_out).unwrap();
        std::fs::write(nested_out.join("notes.txt"), b"existing").unwrap();
        let sum_nested = BatchProcessor::new(in_dir.path().to_path_buf())
            .with_output_dir(Some(nested_out.clone()))
            .run_with_tty(&mut deny, false)
            .unwrap();
        assert_eq!(sum_nested.total_files(), 2);
        assert_eq!(sum_nested.total_skipped(), 1); // existing notes.txt skipped
        assert_eq!(sum_nested.total_success(), 1); // part.3mf written
        assert_eq!(
            std::fs::read(nested_out.join("notes.txt")).unwrap(),
            b"existing"
        );
        assert_eq!(
            read_3mf_from_file(nested_out.join("part.3mf"))
                .unwrap()
                .triangle_count(),
            12
        );
    }

    #[test]
    fn test_batch_options_repair_none_simplify_planar_verbose_and_empty() {
        use crate::io::{read_3mf_from_file_with_thumbnail, write_3mf_to_file_with_thumbnail};
        use crate::test_helpers::make_subdivided_plane;
        use tempfile::tempdir;

        let in_dir = tempdir().unwrap();
        let out_dir = tempdir().unwrap();

        let plane_path = in_dir.path().join("plane.3mf");
        write_3mf_to_file_with_thumbnail(
            &plane_path,
            &make_subdivided_plane(4, 1.0),
            Some(b"EXISTING_THUMB"),
        )
        .unwrap();

        let empty_stl = in_dir.path().join("empty.stl");
        std::fs::write(&empty_stl, b"solid empty\nendsolid empty\n").unwrap();

        let mut prompt = AlwaysPrompt(false);

        // 1. RepairLevel::None with no_thumbnail
        let out_none = out_dir.path().join("none");
        let sum_none = BatchProcessor::new(in_dir.path().to_path_buf())
            .with_output_dir(Some(out_none.clone()))
            .with_repair(crate::RepairLevel::None, 1e-4)
            .with_non_interactive(true)
            .with_thumbnail_options(true, false, false)
            .run_with_tty(&mut prompt, false)
            .unwrap();
        assert_eq!(sum_none.total_success(), 2);
        let (m_none, t_none) =
            read_3mf_from_file_with_thumbnail(out_none.join("plane.3mf")).unwrap();
        assert_eq!(m_none.triangle_count(), 32);
        assert!(t_none.is_none());

        // 2. Planar + QEM simplify + regenerate_thumbnail + verbose(2) + min_island_faces + auto_heal (empty bypassed)
        let out_simp = out_dir.path().join("simp");
        let sum_simp = BatchProcessor::new(in_dir.path().to_path_buf())
            .with_output_dir(Some(out_simp.clone()))
            .with_repair(crate::RepairLevel::Max, 1e-4)
            .with_min_island_faces(2)
            .with_planar_simplification(true, 0.5)
            .with_simplify_options(Some(crate::SimplifyOptions::with_preset(
                crate::SimplifyPreset::High,
            )))
            .with_auto_heal(true)
            .with_verbose(2)
            .with_thumbnail_options(false, true, false)
            .run_with_tty(&mut prompt, false)
            .unwrap();
        assert_eq!(sum_simp.total_success(), 2);
        let (m_simp, t_simp) =
            read_3mf_from_file_with_thumbnail(out_simp.join("plane.3mf")).unwrap();
        assert!(m_simp.triangle_count() < 32);
        let regenerated = t_simp.unwrap();
        assert_ne!(regenerated.as_slice(), b"EXISTING_THUMB");
        assert!(regenerated.starts_with(b"\x89PNG\r\n\x1a\n"));
    }

    #[test]
    fn test_batch_interactive_tty_escalation_rollback_and_thumbnails() {
        use crate::io::{read_3mf_from_file_with_thumbnail, write_3mf_to_file_with_thumbnail};
        use crate::test_helpers::{make_cube_with_attached_fin, make_cube_with_orphan_island};
        use tempfile::tempdir;

        // 1. Interactive escalation accepted heals orphan island + generates STL thumbnail
        let in1 = tempdir().unwrap();
        let out1 = tempdir().unwrap();
        write_3mf_to_file_with_thumbnail(
            in1.path().join("island.3mf"),
            &make_cube_with_orphan_island(),
            None,
        )
        .unwrap();
        std::fs::write(
            in1.path().join("tri.stl"),
            b"solid s\nfacet normal 0 0 1\nouter loop\nvertex 0 0 0\nvertex 1 0 0\nvertex 0 1 0\nendloop\nendfacet\nendsolid\n",
        )
        .unwrap();

        let mut accept_prompt = MockBatchPrompt {
            overwrite: true,
            escalate: true,
            thumb: true,
            escalations: Vec::new(),
            thumb_calls: Vec::new(),
        };
        let sum_accept = BatchProcessor::new(in1.path().to_path_buf())
            .with_output_dir(Some(out1.path().to_path_buf()))
            .with_verbose(1)
            .run_with_tty(&mut accept_prompt, true)
            .unwrap();
        assert_eq!(sum_accept.total_success(), 2);
        assert!(!accept_prompt.escalations.is_empty());
        assert!(accept_prompt.thumb_calls.contains(&false));
        assert!(sum_accept.items[0].details.contains("[Manifold]"));

        // 2. Interactive escalation declined + 3MF existing thumbnail preserved when thumb=false
        let out2 = tempdir().unwrap();
        let in2 = tempdir().unwrap();
        write_3mf_to_file_with_thumbnail(
            in2.path().join("island_thumb.3mf"),
            &make_cube_with_orphan_island(),
            Some(b"KEEP_ME"),
        )
        .unwrap();
        let mut decline_prompt = MockBatchPrompt {
            overwrite: true,
            escalate: false,
            thumb: false,
            escalations: Vec::new(),
            thumb_calls: Vec::new(),
        };
        let sum_decline = BatchProcessor::new(in2.path().to_path_buf())
            .with_output_dir(Some(out2.path().to_path_buf()))
            .run_with_tty(&mut decline_prompt, true)
            .unwrap();
        assert!(sum_decline.items[0].details.contains("[Non-manifold]"));
        assert_eq!(decline_prompt.thumb_calls, vec![true]);
        let (_, preserved) =
            read_3mf_from_file_with_thumbnail(out2.path().join("island_thumb.3mf")).unwrap();
        assert_eq!(preserved.as_deref(), Some(b"KEEP_ME".as_slice()));

        // 3. Interactive escalation on non-closable fin cube reaches QEM simplify prompt + rollback + regen thumb=true
        let in3 = tempdir().unwrap();
        let out3 = tempdir().unwrap();
        write_3mf_to_file_with_thumbnail(
            in3.path().join("fin_cube.3mf"),
            &make_cube_with_attached_fin(),
            Some(b"OLD"),
        )
        .unwrap();
        let mut regen_prompt = MockBatchPrompt {
            overwrite: true,
            escalate: true,
            thumb: true,
            escalations: Vec::new(),
            thumb_calls: Vec::new(),
        };
        let sum_regen = BatchProcessor::new(in3.path().to_path_buf())
            .with_output_dir(Some(out3.path().to_path_buf()))
            .run_with_tty(&mut regen_prompt, true)
            .unwrap();
        assert_eq!(sum_regen.total_success(), 1);
        assert!(regen_prompt.escalations.iter().any(|m| m.contains("QEM")));
        let (_, new_thumb) =
            read_3mf_from_file_with_thumbnail(out3.path().join("fin_cube.3mf")).unwrap();
        assert!(new_thumb.unwrap().starts_with(b"\x89PNG\r\n\x1a\n"));
    }
}
