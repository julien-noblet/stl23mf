use indicatif::{MultiProgress, ProgressBar, ProgressStyle};
use std::io::IsTerminal;

/// Progress reporting wrapper supporting single-file, batch directory, or silent execution.
#[derive(Clone)]
pub enum ProgressReporter {
    /// Disabled or non-terminal output
    Silent,
    /// Single-file conversion progress bar
    Single(ProgressBar),
    /// Batch directory multi-progress bars (global progress + current file task progress)
    Batch {
        global: ProgressBar,
        task: ProgressBar,
        multi: MultiProgress,
    },
}

impl ProgressReporter {
    /// Creates a progress reporter for single-file processing.
    ///
    /// If `enabled` is false or stdout is not a terminal, returns `ProgressReporter::Silent`.
    pub fn new_single(enabled: bool) -> Self {
        if !enabled || !std::io::stdout().is_terminal() {
            return ProgressReporter::Silent;
        }

        Self::create_single_bar(ProgressBar::new(5))
    }

    #[cfg(test)]
    pub(crate) fn new_single_with_target(draw_target: indicatif::ProgressDrawTarget) -> Self {
        Self::create_single_bar(ProgressBar::with_draw_target(Some(5), draw_target))
    }

    fn create_single_bar(pb: ProgressBar) -> Self {
        let style = ProgressStyle::with_template(
            "[{elapsed_precise}] [{bar:30.cyan/blue}] {pos}/{len} ({percent}%) [ETA: {eta_precise}] {msg}",
        )
        .unwrap_or_else(|_| ProgressStyle::default_bar())
        .progress_chars("#>-");

        pb.set_style(style);
        ProgressReporter::Single(pb)
    }

    /// Creates a progress reporter for directory batch processing.
    ///
    /// If `enabled` is false or stdout is not a terminal, returns `ProgressReporter::Silent`.
    pub fn new_batch(enabled: bool, total_files: u64) -> Self {
        if !enabled || !std::io::stdout().is_terminal() {
            return ProgressReporter::Silent;
        }

        Self::create_batch_bars(MultiProgress::new(), total_files)
    }

    #[cfg(test)]
    pub(crate) fn new_batch_with_target(
        total_files: u64,
        draw_target: indicatif::ProgressDrawTarget,
    ) -> Self {
        Self::create_batch_bars(MultiProgress::with_draw_target(draw_target), total_files)
    }

    fn create_batch_bars(multi: MultiProgress, total_files: u64) -> Self {
        let global_style = ProgressStyle::with_template(
            "[{elapsed_precise}] [{bar:30.cyan/blue}] {pos}/{len} files ({percent}%) [ETA: {eta_precise}, {per_sec}]",
        )
        .unwrap_or_else(|_| ProgressStyle::default_bar())
        .progress_chars("#>-");

        let task_style =
            ProgressStyle::with_template(" -> [{bar:20.yellow/dim}] [{pos}/{len}] {msg}")
                .unwrap_or_else(|_| ProgressStyle::default_bar())
                .progress_chars("#>-");

        let global = multi.add(ProgressBar::new(total_files));
        global.set_style(global_style);

        let task = multi.add(ProgressBar::new(5));
        task.set_style(task_style);

        ProgressReporter::Batch {
            global,
            task,
            multi,
        }
    }

    /// Update the current stage description and progress step count.
    pub fn set_stage(&self, step: u64, total: u64, stage_name: impl Into<String>) {
        let msg = stage_name.into();
        match self {
            ProgressReporter::Silent => {}
            ProgressReporter::Single(pb) => {
                pb.set_length(total);
                pb.set_position(step);
                pb.set_message(msg);
            }
            ProgressReporter::Batch { task, .. } => {
                task.set_length(total);
                task.set_position(step);
                task.set_message(msg);
            }
        }
    }

    /// Advance the global batch file counter by one.
    pub fn inc_batch_file(&self) {
        if let ProgressReporter::Batch { global, .. } = self {
            global.inc(1);
        }
    }

    /// Finish current single-file processing or active task.
    pub fn finish_single(&self) {
        match self {
            ProgressReporter::Silent => {}
            ProgressReporter::Single(pb) => {
                pb.finish_and_clear();
            }
            ProgressReporter::Batch { task, .. } => {
                task.set_position(task.length().unwrap_or(0));
                task.set_message("");
            }
        }
    }

    /// Finish batch processing.
    pub fn finish_batch(&self) {
        if let ProgressReporter::Batch { global, task, .. } = self {
            task.finish_and_clear();
            global.finish_and_clear();
        }
    }

    /// Suspend progress display while executing a closure (e.g. for user interactive prompts).
    pub fn suspend<F, R>(&self, f: F) -> R
    where
        F: FnOnce() -> R,
    {
        match self {
            ProgressReporter::Silent => f(),
            ProgressReporter::Single(pb) => pb.suspend(f),
            ProgressReporter::Batch { multi, .. } => multi.suspend(f),
        }
    }

    /// Check if progress reporting is silent.
    pub fn is_silent(&self) -> bool {
        matches!(self, ProgressReporter::Silent)
    }

    /// Print a message to stdout while respecting the active progress bar.
    pub fn println(&self, msg: impl AsRef<str>) {
        let s = msg.as_ref();
        match self {
            ProgressReporter::Silent => println!("{s}"),
            ProgressReporter::Single(pb) => pb.println(s),
            ProgressReporter::Batch { multi, .. } => {
                let _ = multi.println(s);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_progress_reporter_silent_when_disabled() {
        let reporter = ProgressReporter::new_single(false);
        assert!(reporter.is_silent());

        let batch_reporter = ProgressReporter::new_batch(false, 10);
        assert!(batch_reporter.is_silent());
    }

    #[test]
    fn test_progress_reporter_suspend_silent() {
        let reporter = ProgressReporter::Silent;
        let mut executed = false;
        let res = reporter.suspend(|| {
            executed = true;
            42
        });
        assert_eq!(res, 42);
        assert!(executed);
    }

    #[test]
    fn test_progress_reporter_set_stage_silent_no_panic() {
        let reporter = ProgressReporter::Silent;
        reporter.set_stage(1, 5, "Loading mesh");
        reporter.inc_batch_file();
        reporter.finish_single();
        reporter.finish_batch();
    }

    #[test]
    fn test_progress_reporter_single_and_batch_with_hidden_target() {
        use indicatif::ProgressDrawTarget;

        let single = ProgressReporter::new_single_with_target(ProgressDrawTarget::hidden());
        assert!(!single.is_silent());
        single.set_stage(2, 5, "Repairing");
        let val = single.suspend(|| 99);
        assert_eq!(val, 99);
        single.println("single message");
        single.inc_batch_file(); // no-op for Single
        single.finish_batch(); // no-op for Single
        single.finish_single();

        let batch = ProgressReporter::new_batch_with_target(3, ProgressDrawTarget::hidden());
        assert!(!batch.is_silent());
        batch.set_stage(1, 5, "Loading");
        batch.inc_batch_file();
        let bval = batch.suspend(|| "ok");
        assert_eq!(bval, "ok");
        batch.println("batch message");
        batch.finish_single();
        batch.finish_batch();
    }
}
