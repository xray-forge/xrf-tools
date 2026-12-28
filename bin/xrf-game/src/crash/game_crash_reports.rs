use std::io;
use std::path::{Path, PathBuf};

use xrf_logging::LogTimestamp;

use crate::crash::game_crash_context::GameCrashContext;
use crate::crash::game_crash_report::GameCrashReport;

/// Crash report store that keeps the newest [`Self::KEPT_REPORTS`].
///
/// Each crash has a directory named `<UTC time>.<process>`, such as `2026-12-07T19-23-25Z.28012`, with the report and
/// copies of the run's log and settings, so a crash outlives the pruning of logs. A panic or a native crash adds the
/// run's dump.
pub struct GameCrashReports {
  directory: PathBuf,
}

impl GameCrashReports {
  /// Number of reports kept, including the new one.
  pub const KEPT_REPORTS: usize = 10;

  /// Report file name within a crash's directory.
  pub const REPORT_FILE: &'static str = "report.txt";

  /// Name of the run's log copy within a crash's directory.
  pub const LOG_FILE: &'static str = "xrf-game.log";

  /// Name of the settings copy within a crash's directory.
  pub const SETTINGS_FILE: &'static str = "settings.ltx";

  /// Name of the run's minidump within a crash's directory.
  pub const DUMP_FILE: &'static str = "crash.dmp";

  /// Creates the store over `directory`, made on the first write.
  pub fn new(directory: PathBuf) -> Self {
    Self { directory }
  }

  /// Returns the directory of the crash of `process` at `time`, which may not exist yet.
  pub fn get_crash_directory(&self, time: LogTimestamp, process: u32) -> PathBuf {
    self.directory.join(format!("{}.{process}", time.format_file_stamp()))
  }

  /// Saves `report` where its run keeps its reports, and returns the crash's directory. A report that cannot be saved
  /// is logged.
  pub fn save(report: &GameCrashReport) -> Option<PathBuf> {
    let reports: Self = Self::new(report.context.reports.clone()?);

    match reports.write(report) {
      Ok(directory) => {
        log::info!("Crash report saved in '{}'", directory.display());
        Some(directory)
      }
      Err(error) => {
        log::error!("The crash report cannot be saved: {error}");
        None
      }
    }
  }

  /// Writes `report` with copies of its run's log and settings into its crash's directory, after pruning the oldest
  /// reports, and returns that directory. A copy that fails is logged and left out.
  ///
  /// # Errors
  ///
  /// Returns the filesystem error when the directory or report cannot be written.
  pub fn write(&self, report: &GameCrashReport) -> io::Result<PathBuf> {
    let context: &GameCrashContext = &report.context;
    let directory: PathBuf = self.get_crash_directory(report.time, context.process);
    // Looked for now, since a run that started without settings may have saved some.
    let settings_file: Option<&Path> = context.settings_file.as_deref().filter(|file| file.is_file());

    xrf_fs::create_dir_all(&self.directory)?;
    self.prune();
    xrf_fs::create_dir_all(&directory)?;
    xrf_fs::write(directory.join(Self::REPORT_FILE), report.to_string())?;

    let copies = [
      (context.log_file.as_deref(), Self::LOG_FILE),
      (settings_file, Self::SETTINGS_FILE),
    ];

    for (source, name) in copies {
      if let Some(source) = source
        && let Err(error) = xrf_fs::copy(source, directory.join(name))
      {
        log::warn!("The crash report keeps no copy of '{}': {error}", source.display());
      }
    }

    Ok(directory)
  }

  /// Removes the oldest reports so that at most [`Self::KEPT_REPORTS`] remain with the new one. Only directories that
  /// hold a report count, so nothing else here is touched.
  fn prune(&self) {
    let Ok(entries) = xrf_fs::read_dir(&self.directory) else {
      return;
    };
    let mut directories: Vec<PathBuf> = entries
      .filter_map(Result::ok)
      .map(|entry| entry.path())
      .filter(|path| path.join(Self::REPORT_FILE).is_file())
      .collect();

    // Names start with their UTC second, so they sort oldest first.
    directories.sort();

    let excess: usize = directories.len().saturating_sub(Self::KEPT_REPORTS - 1);

    for directory in directories.into_iter().take(excess) {
      if let Err(error) = xrf_fs::remove_dir_all(&directory) {
        log::warn!(
          "An old crash report '{}' cannot be removed: {error}",
          directory.display()
        );
      }
    }
  }
}
