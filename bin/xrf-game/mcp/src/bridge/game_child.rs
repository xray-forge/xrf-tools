use std::io::ErrorKind;
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use xrf_error::{XrfError, XrfResult};

use crate::bridge::game_channel::GameChannel;
use crate::bridge::game_exit::GameExit;

/// A game the bridge started as its child, the line protocol over its standard input and output. Its standard error is
/// not piped: its log file holds every record. Dropped, it closes the game's input, which quits it, and kills it only
/// where it does not quit in time.
pub(crate) struct GameChild {
  /// The game's process.
  child: Child,
  /// The line protocol over its standard streams.
  pub(crate) channel: GameChannel,
}

impl GameChild {
  /// How long a dropped or quitting game is given to exit before it is killed.
  const EXIT_WAIT: Duration = Duration::from_secs(15);

  /// How often a wait for the game's exit looks again.
  const EXIT_POLL: Duration = Duration::from_millis(50);

  /// Starts `executable` with `arguments` and its control endpoint on, each argument handed to the process as one word,
  /// never through a shell, so no value an agent gave is read as anything but its option's.
  ///
  /// # Errors
  ///
  /// Returns why the game cannot be started.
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

  /// Whether the game still runs.
  pub(crate) fn is_running(&mut self) -> bool {
    matches!(self.child.try_wait(), Ok(None))
  }

  /// The game's process id, which its log's name ends with.
  pub(crate) fn get_process(&self) -> u32 {
    self.child.id()
  }

  /// How the game exited, waiting up to `within` for it to: a game whose output closed is exiting. None where it still
  /// runs then.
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

  /// Quits the game: closes its input, which it reads as a quit, and waits for it to exit, killing it where it does
  /// not.
  ///
  /// # Errors
  ///
  /// Returns why its exit could not be waited for.
  pub(crate) fn quit(mut self) -> XrfResult<GameExit> {
    self.close_and_wait().map(GameExit::of)
  }

  /// Closes the game's input and waits [`Self::EXIT_WAIT`] for it to exit, killing it where it does not.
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
