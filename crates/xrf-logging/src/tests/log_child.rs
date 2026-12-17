use std::io::BufReader;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::Arc;

use xrf_fs::File;

use crate::levels::log_levels::LogLevels;
use crate::log_filter::LogFilter;
use crate::log_setup::LogSetup;
use crate::read::log_record::LogRecord;
use crate::read::log_records::LogRecords;

/// An ignored test run as a process of its own, since a process installs one logger.
pub(super) struct LogChild;

impl LogChild {
  /// Log directory the parent passes to the child; a test run without it is no child and does nothing.
  const DIRECTORY: &'static str = "XRF_LOGGING_TEST_DIRECTORY";

  /// Runs ignored test `name`, its module first, in its own process with `environment` and log directory, and returns
  /// the records it logged.
  pub(super) fn run(name: &str, environment: &[(&str, &str)]) -> Vec<LogRecord> {
    let directory: PathBuf = std::env::temp_dir().join(format!(
      "xrf-logging-{}-{}",
      name.replace("::", "-"),
      std::process::id()
    ));

    let _ = xrf_fs::remove_dir_all(&directory);

    let output: Output = Command::new(std::env::current_exe().expect("this executable"))
      .args([&format!("tests::{name}"), "--exact", "--ignored", "--test-threads=1"])
      .envs(environment.iter().copied())
      .env(Self::DIRECTORY, &directory)
      .output()
      .expect("the child test runs");
    let log: PathBuf = xrf_fs::read_dir(&directory)
      .unwrap_or_else(|_| panic!("the child's log directory: {}", String::from_utf8_lossy(&output.stdout)))
      .filter_map(Result::ok)
      .map(|entry| entry.path())
      .find(|path| path.extension().is_some_and(|extension| extension == "log"))
      .unwrap_or_else(|| panic!("the child's log: {}", String::from_utf8_lossy(&output.stdout)));
    let records: Vec<LogRecord> = LogRecords::new(BufReader::new(File::open(&log).expect("opened")), 0).collect();

    let _ = xrf_fs::remove_dir_all(&directory);

    records
  }

  /// Installs the logger into the parent's directory with levels of `rules`; `None` when no parent runs this.
  pub(super) fn install(rules: LogFilter) -> Option<Arc<LogLevels>> {
    let directory: PathBuf = std::env::var_os(Self::DIRECTORY)?.into();
    let levels: Arc<LogLevels> = Arc::new(LogLevels::new(rules));

    LogSetup {
      application: "xrf-logging-test",
      version: String::from("0"),
      directories: vec![directory],
      levels: Arc::clone(&levels),
      tail: None,
      watches: None,
    }
    .install()
    .expect("the log opens");

    Some(levels)
  }
}
