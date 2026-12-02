use std::io::ErrorKind;
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use xrf_error::{XrfError, XrfResult};

use crate::bridge::game_channel::GameChannel;
use crate::bridge::game_exit::GameExit;

/// Game started as the bridge's child, using the line protocol over its standard input and output. Standard error is
/// not piped; the log file holds every record. Dropping it closes the input, which quits the game, killing it only if
/// it does not exit in time.
pub(crate) struct GameChild {
  /// Game process.
  child: Child,
  /// Line protocol over its standard streams.
  pub(crate) channel: GameChannel,
}

impl GameChild {
  /// Exit timeout before a dropped or quitting game is killed.
  const EXIT_WAIT: Duration = Duration::from_secs(15);

  /// Exit poll interval.
  const EXIT_POLL: Duration = Duration::from_millis(50);

  /// Starts `executable` with `arguments` and the control endpoint on, passing each argument as one word, never through
  /// a shell, so agent values are never reinterpreted.
  ///
  /// # Errors
  ///
  /// Returns an error when the game cannot start.
  pub(crate) fn start(executable: &Path, arguments: &[String]) -> XrfResult<Self> {
    let mut child: Child = Command::new(executable)
      .args(arguments)
      .arg("--mcp")
      .stdin(Stdio::piped())
      .stdout(Stdio::piped())
      .stderr(Stdio::null())
      .spawn()
      .map_err(|error| {
        XrfError::new_io_error(format!("{} cannot start: {error}", executable.display()), error.kind())
      })?;
    let output: ChildStdout = child
      .stdout
      .take()
      .ok_or_else(|| XrfError::new_io_error("the game's output is not piped", ErrorKind::BrokenPipe))?;
    let input: ChildStdin = child
      .stdin
      .take()
      .ok_or_else(|| XrfError::new_io_error("the game's input is not piped", ErrorKind::BrokenPipe))?;

    Ok(Self {
      child,
      channel: GameChannel::new(Box::new(input), output, "xrf-game-mcp-output")?,
    })
  }

  /// Returns whether the game still runs.
  pub(crate) fn is_running(&mut self) -> bool {
    matches!(self.child.try_wait(), Ok(None))
  }

  /// Returns the process id, which ends its log's name.
  pub(crate) fn get_process(&self) -> u32 {
    self.child.id()
  }

  /// Waits up to `within` for the game to exit, as one with closed output is doing, returning how; `None` if it still
  /// runs.
  pub(crate) fn wait_exit(&mut self, within: Duration) -> Option<GameExit> {
    let deadline: Instant = Instant::now() + within;

    loop {
      match self.child.try_wait() {
        Ok(Some(status)) => return Some(GameExit::of(status)),
        Ok(None) if Instant::now() < deadline => thread::sleep(Self::EXIT_POLL),
        _ => return None,
      }
    }
  }

  /// Quits the game by closing its input, waiting for its exit, and killing it if needed.
  ///
  /// # Errors
  ///
  /// Returns an error when its exit cannot be awaited.
  pub(crate) fn quit(mut self) -> XrfResult<GameExit> {
    self.close_and_wait().map(GameExit::of)
  }

  /// Closes the input and waits [`Self::EXIT_WAIT`] for exit, killing the game otherwise.
  fn close_and_wait(&mut self) -> XrfResult<ExitStatus> {
    self.channel.close_input();

    let deadline: Instant = Instant::now() + Self::EXIT_WAIT;

    loop {
      if let Some(status) = self.child.try_wait()? {
        return Ok(status);
      }

      if Instant::now() >= deadline {
        log::warn!("The game did not exit within {:?}; killing it", Self::EXIT_WAIT);
        self.child.kill()?;

        return Ok(self.child.wait()?);
      }

      thread::sleep(Self::EXIT_POLL);
    }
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
