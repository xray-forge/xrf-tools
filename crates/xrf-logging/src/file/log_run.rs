use std::io;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use xrf_error::{XrfError, XrfResult};

use crate::file::log_file::LogFile;
use crate::file::log_run_name::LogRunName;

/// This run's log ([`LogRunName`]) in the first writable logs directory, with recent runs kept beside it. Runs are kept
/// or pruned whole, companion files included.
pub struct LogRun {
  pub log: LogFile,
  name: LogRunName,
  directory: PathBuf,
}

impl LogRun {
  /// Runs a directory keeps, this run included.
  pub const KEPT_RUNS: usize = 10;

  /// Opens this run's log for `application` in the first of `directories` that accepts it, creating it when missing.
  ///
  /// # Errors
  ///
  /// Returns each directory's error when none accepts the log.
  pub fn open(application: &'static str, directories: &[PathBuf]) -> XrfResult<Self> {
    let name: LogRunName = LogRunName::new(application, SystemTime::now(), std::process::id());
    let mut refusals: Vec<String> = Vec::new();

    for directory in directories {
      match Self::create_in(directory, name) {
        Ok(run) => return Ok(run),
        Err(error) => refusals.push(format!("'{}': {error}", directory.display())),
      }
    }

    Err(XrfError::io(refusals.join("; "), ErrorKind::Other))
  }

  /// Creates a companion file beside the run's log, named with `suffix` such as `.ui.log`, pruned with the log.
  ///
  /// # Errors
  ///
  /// Returns the filesystem error when the file cannot be created.
  pub fn create_companion(&self, suffix: &str) -> io::Result<LogFile> {
    LogFile::create(self.directory.join(self.name.format_companion(suffix)))
  }

  /// Creates run `name`'s log in `directory`, creating it when missing, after pruning old runs.
  ///
  /// # Errors
  ///
  /// Returns the filesystem error when the directory or log cannot be created.
  pub(crate) fn create_in(directory: &Path, name: LogRunName) -> io::Result<Self> {
    xrf_fs::create_dir_all(directory)?;
    Self::prune(directory, name);

    Ok(Self {
      log: LogFile::create(directory.join(name.format_log()))?,
      name,
      directory: directory.to_path_buf(),
    })
  }

  /// Removes the oldest runs of `about`'s application so at most [`Self::KEPT_RUNS`] remain with the new run. Files
  /// that cannot be removed, such as ones a running instance holds, stay for the next run to retry.
  fn prune(directory: &Path, about: LogRunName) {
    let Ok(entries) = xrf_fs::read_dir(directory) else {
      return;
    };
    let names: Vec<String> = entries
      .filter_map(Result::ok)
      .filter_map(|entry| entry.file_name().into_string().ok())
      .collect();
    let mut runs: Vec<LogRunName> = names
      .iter()
      .filter_map(|name| LogRunName::parse_log(about.get_application(), name))
      .collect();

    runs.sort();

    let excess: usize = runs.len().saturating_sub(Self::KEPT_RUNS - 1);

    for run in runs.into_iter().take(excess) {
      let log: String = run.format_log();
      let is_alone: bool = names
        .iter()
        .filter(|name| run.is_own_file(name) && **name != log)
        .all(|name| xrf_fs::remove_file(directory.join(name)).is_ok());

      // The log goes last, as the next run finds this one by it.
      if is_alone {
        let _ = xrf_fs::remove_file(directory.join(log));
      }
    }
  }
}
