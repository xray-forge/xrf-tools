use std::io::ErrorKind;
use std::path::Path;
use std::process::{Child, ChildStderr, Command, Stdio};
use std::time::Duration;

use xrf_error::{XrfError, XrfResult};

use crate::bridge::game_exit::GameExit;
use crate::bridge::game_stderr_tail::GameStderrTail;

/// Child game running `verify`: a recording replayed to its end with no window, settings or endpoint.
///
/// The verdict is its exit code. Only its standard error is piped, for the tail saying why it refused its command line.
/// Dropping it while it runs kills it, since it has no input to close.
pub(crate) struct GameHeadlessChild {
  /// Game process.
  child: Child,
  /// End of its standard error.
  errors: GameStderrTail,
}

impl GameHeadlessChild {
  /// Starts `executable` with `arguments`, a command line naming `verify`.
  ///
  /// Arguments are passed as separate words without a shell, so agent values are never reinterpreted.
  ///
  /// # Errors
  ///
  /// Returns an error when the game cannot start.
  pub(crate) fn start(executable: &Path, arguments: &[String]) -> XrfResult<Self> {
    let mut child: Child = Command::new(executable)
      .args(arguments)
      .stdin(Stdio::null())
      .stdout(Stdio::null())
      .stderr(Stdio::piped())
      .spawn()
      .map_err(|error| XrfError::io(format!("{} cannot start: {error}", executable.display()), error.kind()))?;
    let errors: ChildStderr = child
      .stderr
      .take()
      .ok_or_else(|| XrfError::io("the game's standard error is not piped", ErrorKind::BrokenPipe))?;

    Ok(Self {
      child,
      errors: GameStderrTail::drain(errors, "xrf-game-mcp-headless-errors")?,
    })
  }

  /// Returns the process id, which ends its log's name.
  pub(crate) fn get_process(&self) -> u32 {
    self.child.id()
  }

  /// Waits up to `within` for the game to exit, returning how; `None` if it still runs.
  pub(crate) fn wait_exit(&mut self, within: Duration) -> Option<GameExit> {
    GameExit::wait(&mut self.child, within).ok().flatten()
  }

  /// Returns the end of an exited game's standard error (`GameStderrTail::wait_tail`).
  pub(crate) fn read_errors(&self) -> Option<String> {
    self.errors.wait_tail()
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
