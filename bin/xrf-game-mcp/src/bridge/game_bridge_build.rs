use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// Comparison of the running bridge with the last built one.
///
/// A launcher may run a copy that keeps the built file's modified time, so a build can replace the bridge during a
/// session.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GameBridgeBuild {
  /// Running executable.
  running: PathBuf,
  /// Built bridge path: `xrf-game-mcp` beside the running one.
  built: PathBuf,
}

impl GameBridgeBuild {
  /// Built bridge file name without executable suffix.
  pub const BUILT_NAME: &'static str = "xrf-game-mcp";

  /// Creates the comparison of `running` with the build at `built`.
  pub fn new(running: PathBuf, built: PathBuf) -> Self {
    Self { running, built }
  }

  /// Locates this process's build and the bridge built beside it; `None` when the system does not report the
  /// executable.
  pub fn locate() -> Option<Self> {
    let running: PathBuf = std::env::current_exe().ok()?;
    let built: PathBuf = running
      .parent()?
      .join(format!("{}{}", Self::BUILT_NAME, std::env::consts::EXE_SUFFIX));

    Some(Self::new(running, built))
  }

  /// Describes how much newer the built bridge is and that reconnecting the server runs it.
  ///
  /// Returns `None` when the built file itself runs, nothing is built, or it is less than a second newer.
  pub fn describe_newer(&self) -> Option<String> {
    if self.running == self.built {
      return None;
    }

    let newer: Duration = Self::read_modified(&self.built)?
      .duration_since(Self::read_modified(&self.running)?)
      .ok()
      // A copy may keep its time only to the millisecond, so a difference below a second is the same build.
      .filter(|newer| newer.as_secs() > 0)?;

    Some(format!(
      "A newer build of the bridge stands at '{}', written {} s after the one this session runs; reconnect the \
       xrf-game server to run it.",
      self.built.display(),
      newer.as_secs()
    ))
  }

  /// Returns `file`'s modified time, if readable.
  fn read_modified(file: &Path) -> Option<SystemTime> {
    file.metadata().and_then(|metadata| metadata.modified()).ok()
  }
}
