use std::io;
use std::path::{Path, PathBuf};

use xrf_logging::LogTimestamp;

use crate::crash::game_crash_context::GameCrashContext;
use crate::crash::game_crash_report::GameCrashReport;

/// Crash report store that keeps the newest [`Self::KEPT_REPORTS`] crashes, and as many freezes and lost GPUs.
///
/// Each crash has a directory named `<UTC time>.<process>`, such as `2026-12-07T19-23-25Z.28012`, with the report and
/// copies of the run's log and settings, so a crash outlives the pruning of logs. A panic, a native crash or a freeze
/// adds the run's dump. The directory of a freeze or a lost GPU has an extension of its own.
pub struct GameCrashReports {
  directory: PathBuf,
}

impl GameCrashReports {
  /// Number of reports of a kind kept, including the new one. Other kinds thus never push out a crash.
  pub const KEPT_REPORTS: usize = 10;

  /// Extension of a freeze's directory.
  pub const FREEZE_EXTENSION: &'static str = "freeze";

  /// Extension of a lost GPU's directory.
  pub const GPU_EXTENSION: &'static str = "gpu";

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

  /// Returns the directory of `report`, which may not exist yet.
  pub fn get_report_directory(&self, report: &GameCrashReport) -> PathBuf {
    let directory: PathBuf = self.get_crash_directory(report.time, report.context.process);

    let extensions: [Option<String>; 2] = [
      report.get_number().map(|number| number.to_string()),
      report.get_extension().map(String::from),
    ];

    extensions
      .into_iter()
      .flatten()
      .fold(directory, |directory, extension| {
        directory.with_added_extension(extension)
      })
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

  /// Writes `report` with copies of its run's log and settings into its crash's directory, and returns that directory.
  /// A new one takes the oldest reports' place; one written again is replaced. A copy that fails is logged and left
  /// out.
  ///
  /// # Errors
  ///
  /// Returns the filesystem error when the directory or report cannot be written.
  pub fn write(&self, report: &GameCrashReport) -> io::Result<PathBuf> {
    let context: &GameCrashContext = &report.context;
    let directory: PathBuf = self.get_report_directory(report);
    // Looked for now, since a run that started without settings may have saved some.
    let settings_file: Option<&Path> = context.settings_file.as_deref().filter(|file| file.is_file());

    xrf_fs::create_dir_all(&self.directory)?;

    if !directory.join(Self::REPORT_FILE).is_file() {
      self.prune(&directory, report.get_extension());
    }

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

  /// Returns the extension of the report's directory at `path` that tells its kind. A crash's ends with its process id.
  fn find_kind(path: &Path) -> Option<&'static str> {
    [Self::FREEZE_EXTENSION, Self::GPU_EXTENSION]
      .into_iter()
      .find(|kind| path.extension().is_some_and(|extension| extension == *kind))
  }

  /// Removes the oldest reports of the kind whose directories have `extension`, so that at most
  /// [`Self::KEPT_REPORTS`] remain with the new one at `created`. Only directories that hold a report or a dump count,
  /// so nothing else here is touched.
  fn prune(&self, created: &Path, extension: Option<&str>) {
    let Ok(entries) = xrf_fs::read_dir(&self.directory) else {
      return;
    };
    let mut directories: Vec<PathBuf> = entries
      .filter_map(Result::ok)
      .map(|entry| entry.path())
      .filter(|path| path != created)
      // A dump alone is left by a monitor that ended before the report.
      .filter(|path| {
        [Self::REPORT_FILE, Self::DUMP_FILE]
          .iter()
          .any(|file| path.join(file).is_file())
      })
      .filter(|path| Self::find_kind(path) == extension)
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
