use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use xrf_error::{XrfError, XrfResult};

use crate::bridge::game_exit::GameExit;

/// Game started as the bridge's child to replay a recording to its end with no window, settings or endpoint, as
/// `--headless` runs it: nothing to ask, so none of its standard streams is piped, the log file holding every record
/// and its exit code the verdict. Dropping it while it runs kills it, since it has no input to close.
pub(crate) struct GameHeadlessChild {
  /// Game process.
  child: Child,
}

impl GameHeadlessChild {
  /// Starts `executable` with `arguments`, a command line naming `--headless`, passing each argument as one word, never
  /// through a shell, so agent values are never reinterpreted.
  ///
  /// # Errors
  ///
  /// Returns an error when the game cannot start.
  pub(crate) fn start(executable: &Path, arguments: &[String]) -> XrfResult<Self> {
    let child: Child = Command::new(executable)
      .args(arguments)
      .stdin(Stdio::null())
      .stdout(Stdio::null())
      .stderr(Stdio::null())
      .spawn()
      .map_err(|error| XrfError::io(format!("{} cannot start: {error}", executable.display()), error.kind()))?;

    Ok(Self { child })
  }

  /// Returns the process id, which ends its log's name.
  pub(crate) fn get_process(&self) -> u32 {
    self.child.id()
  }

  /// Waits up to `within` for the game to exit, returning how; `None` if it still runs.
  pub(crate) fn wait_exit(&mut self, within: Duration) -> Option<GameExit> {
    GameExit::wait(&mut self.child, within).ok().flatten()
  }
}

impl Drop for GameHeadlessChild {
  fn drop(&mut self) {
    if matches!(self.child.try_wait(), Ok(None))
      && let Err(error) = self.child.kill().and_then(|()| self.child.wait().map(drop))
    {
      log::warn!("The game could not be stopped: {error}");
    }
  }
}
