use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// Which build of the bridge a session runs, against the one a build last wrote. A launcher may run a copy of the
/// built bridge under a name of its own, so a build can write the next while a session runs this one; the copy keeps
/// the built file's modified time. A session keeps its copy until its server is reconnected, so the bridge says so
/// where a newer build stands beside it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GameBridgeBuild {
  /// The executable this bridge runs from.
  running: PathBuf,
  /// Where a build writes the bridge: `xrf-game-mcp` beside the running one.
  built: PathBuf,
}

impl GameBridgeBuild {
  /// The bridge's file name as a build writes it, its executable suffix aside.
  pub const BUILT_NAME: &'static str = "xrf-game-mcp";

  /// The build `running` runs, against the bridge a build writes at `built`.
  pub fn new(running: PathBuf, built: PathBuf) -> Self {
    Self { running, built }
  }

  /// The build this process runs, against the bridge built beside it; none where the system does not say which
  /// executable runs.
  pub fn locate() -> Option<Self> {
    let running: PathBuf = std::env::current_exe().ok()?;
    let built: PathBuf = running
      .parent()?
      .join(format!("{}{}", Self::BUILT_NAME, std::env::consts::EXE_SUFFIX));

    Some(Self::new(running, built))
  }

  /// What a session is told where a newer build stands where builds are written than the one it runs: how much
  /// newer, and that reconnecting its server runs it. None where it runs the built file itself, none is built, or the
  /// built one is not a second or more newer.
  pub fn describe_newer(&self) -> Option<String> {
    if self.running == self.built {
      return None;
    }

    let newer: Duration = Self::read_modified(&self.built)?
      .duration_since(Self::read_modified(&self.running)?)
      .ok()
      // A copy's time may be kept only to the millisecond, so less than a second newer is the same build.
      .filter(|newer| newer.as_secs() > 0)?;

    Some(format!(
      "A newer build of the bridge stands at '{}', written {} s after the one this session runs; reconnect the \
       xrf-game server to run it.",
      self.built.display(),
      newer.as_secs()
    ))
  }

  /// When `file` was last written, none where it cannot be read.
  fn read_modified(file: &Path) -> Option<SystemTime> {
    file.metadata().and_then(|metadata| metadata.modified()).ok()
  }
}
