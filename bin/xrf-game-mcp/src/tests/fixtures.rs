use std::fs;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};

use log::{Level, Record};
use xrf_logging::{LogLayout, LogTimestamp};

/// Creates an empty temporary directory named for `name` and this test process.
pub(crate) fn create_directory(name: &str) -> PathBuf {
  let directory: PathBuf = std::env::temp_dir().join(format!("xrf-game-mcp-{name}-{}", std::process::id()));

  let _ = fs::remove_dir_all(&directory);
  fs::create_dir_all(&directory).expect("the directory is made");

  directory
}

/// Formats the game logger's line for a `level` record by `target` saying `text`, `second` seconds into a day.
pub(crate) fn create_line(second: u64, level: Level, target: &str, text: &str) -> String {
  LogLayout::format_line(
    &Record::builder()
      .level(level)
      .target(target)
      .args(format_args!("{text}"))
      .build(),
    &LogTimestamp::of_unix_millis(1_795_910_400_000 + second * 1_000),
  )
}

/// Exited process whose handle is kept, so Windows does not reuse its id meanwhile: this test executable listing its
/// tests.
pub(crate) struct ExitedProcess {
  /// Exited process, whose handle blocks id reuse.
  child: Child,
}

impl ExitedProcess {
  /// Runs this test executable listing its tests and waits for exit.
  pub(crate) fn run() -> Self {
    let mut child: Child = Command::new(std::env::current_exe().expect("this executable"))
      .arg("--list")
      .stdout(Stdio::null())
      .stderr(Stdio::null())
      .spawn()
      .expect("started");

    child.wait().expect("exited");

    Self { child }
  }

  /// Returns the process id.
  pub(crate) fn get_id(&self) -> u32 {
    self.child.id()
  }
}
