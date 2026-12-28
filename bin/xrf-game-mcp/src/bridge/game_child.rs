use std::io::ErrorKind;
use std::path::Path;
use std::process::{Child, ChildStderr, ChildStdin, ChildStdout, Command, Stdio};
use std::time::Duration;

use xrf_error::{XrfError, XrfResult};
use xrf_game_wire::GameLaunch;

use crate::bridge::game_channel::GameChannel;
use crate::bridge::game_exit::GameExit;
use crate::bridge::game_stderr_tail::GameStderrTail;

/// Game started as the bridge's child, driven over its standard input and output.
///
/// Its standard error is drained for its tail, which says why it refused its command line. Dropping it closes the
/// input, which quits the game, and kills it if it does not exit in time.
pub(crate) struct GameChild {
  /// Game process.
  child: Child,
  /// Line protocol over its standard streams.
  pub(crate) channel: GameChannel,
  /// End of its standard error.
  errors: GameStderrTail,
}

impl GameChild {
  /// Exit timeout before a dropped or quitting game is killed: its own shutdown limit, with time left for the log.
  const EXIT_WAIT: Duration = GameLaunch::SHUTDOWN_LIMIT.saturating_add(Duration::from_secs(5));

  /// Starts `executable` with `arguments`, whose `--mcp` serves the control endpoint on its standard streams.
  ///
  /// Arguments are passed as separate words without a shell, so agent values are never reinterpreted.
  ///
  /// # Errors
  ///
  /// Returns an error when the game cannot start.
  pub(crate) fn start(executable: &Path, arguments: &[String]) -> XrfResult<Self> {
    let mut child: Child = Command::new(executable)
      .args(arguments)
      .stdin(Stdio::piped())
      .stdout(Stdio::piped())
      .stderr(Stdio::piped())
      .spawn()
      .map_err(|error| XrfError::io(format!("{} cannot start: {error}", executable.display()), error.kind()))?;
    let output: ChildStdout = child
      .stdout
      .take()
      .ok_or_else(|| XrfError::io("the game's output is not piped", ErrorKind::BrokenPipe))?;
    let input: ChildStdin = child
      .stdin
      .take()
      .ok_or_else(|| XrfError::io("the game's input is not piped", ErrorKind::BrokenPipe))?;
    let errors: ChildStderr = child
      .stderr
      .take()
      .ok_or_else(|| XrfError::io("the game's standard error is not piped", ErrorKind::BrokenPipe))?;

    Ok(Self {
      child,
      channel: GameChannel::new(Box::new(input), output, "xrf-game-mcp-output")?,
      errors: GameStderrTail::drain(errors, "xrf-game-mcp-errors")?,
    })
  }

  /// Returns the end of an exited game's standard error (`GameStderrTail::wait_tail`).
  pub(crate) fn read_errors(&self) -> Option<String> {
    self.errors.wait_tail()
  }

  /// Returns whether the game still runs.
  pub(crate) fn is_running(&mut self) -> bool {
    matches!(self.child.try_wait(), Ok(None))
  }

  /// Returns the process id, which ends its log's name.
  pub(crate) fn get_process(&self) -> u32 {
    self.child.id()
  }

  /// Waits up to `within` for the game to exit by itself and returns its exit; `None` if it still runs.
  pub(crate) fn wait_exit(&mut self, within: Duration) -> Option<GameExit> {
    GameExit::wait(&mut self.child, within).ok().flatten()
  }

  /// Quits the game by closing its input, waiting for its exit, and killing it if needed.
  ///
  /// # Errors
  ///
  /// Returns an error when its exit cannot be awaited.
  pub(crate) fn quit(mut self) -> XrfResult<GameExit> {
    self.close_and_wait()
  }

  /// Closes the input and waits [`Self::EXIT_WAIT`] for exit, killing the game otherwise.
  fn close_and_wait(&mut self) -> XrfResult<GameExit> {
    self.channel.close_input();

    if let Some(exit) = GameExit::wait(&mut self.child, Self::EXIT_WAIT)? {
      return Ok(exit);
    }

    log::warn!("The game did not exit within {:?}; killing it", Self::EXIT_WAIT);
    self.child.kill()?;

    Ok(GameExit::of(self.child.wait()?))
  }
}

impl Drop for GameChild {
  fn drop(&mut self) {
    if self.is_running()
      && let Err(error) = self.close_and_wait()
    {
      log::warn!("The game could not be stopped: {error}");
    }
  }
}
