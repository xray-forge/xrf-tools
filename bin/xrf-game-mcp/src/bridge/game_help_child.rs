use std::io::{self, Read};
use std::path::Path;
use std::process::{Child, ChildStdout, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::Duration;

use serde_json::Value;
use xrf_game_wire::GameDescription;

use crate::bridge::game_described::GameDescribed;
use crate::bridge::game_exit::GameExit;

/// Child game describing itself (`xrf-game help --json`) before anything of a run starts.
///
/// Its standard output is read on a separate thread, so a full pipe never blocks it. Dropping it while it runs kills
/// it.
pub(crate) struct GameHelpChild {
  /// Game process.
  child: Child,
  /// Whole standard output of the process.
  output: Receiver<io::Result<Vec<u8>>>,
}

impl GameHelpChild {
  /// Time the game gets to start its process, load its libraries and print its description.
  pub(crate) const WAIT: Duration = Duration::from_secs(30);

  /// Command line that prints the description.
  const ARGUMENTS: [&'static str; 2] = ["help", "--json"];

  /// Runs `executable` and reads the description it prints, waiting up to `within`.
  ///
  /// # Errors
  ///
  /// Returns the reason, without naming `executable`, when the game cannot start, is late (it is stopped), exits with a
  /// code other than 0, or prints no description this bridge reads.
  pub(crate) fn describe(executable: &Path, within: Duration) -> Result<GameDescription, String> {
    let mut game: Self = Self::start(executable)?;
    let said: String = format!("`{}`", Self::ARGUMENTS.join(" "));
    let exit: GameExit = GameExit::wait(&mut game.child, within)
      .map_err(|error| format!("{said} cannot be awaited: {error}"))?
      .ok_or_else(|| format!("{said} did not answer within {} s; it is stopped", within.as_secs()))?;

    if exit.code != Some(0) {
      return Err(format!("{said} exited with {exit}"));
    }

    let written: Vec<u8> = game
      .output
      .recv_timeout(within)
      .map_err(|_| format!("{said} left its output open"))?
      .map_err(|error| format!("{said}'s output does not read: {error}"))?;
    serde_json::from_slice::<Value>(&written)
      .map_err(|error| error.to_string())
      .and_then(GameDescribed::read)
      .map_err(|reason| format!("{said} wrote no description this bridge reads: {reason}"))
  }

  /// Starts `executable` describing itself, with its output read on a separate thread.
  ///
  /// # Errors
  ///
  /// Returns the reason when the game cannot start.
  fn start(executable: &Path) -> Result<Self, String> {
    let mut child: Child = Command::new(executable)
      .args(Self::ARGUMENTS)
      .stdin(Stdio::null())
      .stdout(Stdio::piped())
      .stderr(Stdio::null())
      .spawn()
      .map_err(|error| format!("it cannot start: {error}"))?;
    let Some(mut stdout) = child.stdout.take() else {
      return Err(String::from("its output is not piped"));
    };
    let (sender, output) = mpsc::channel::<io::Result<Vec<u8>>>();

    thread::Builder::new()
      .name(String::from("xrf-game-mcp-help"))
      .spawn(move || {
        let _ = sender.send(Self::read_all(&mut stdout));
      })
      .map_err(|error| format!("its output cannot be read: {error}"))?;

    Ok(Self { child, output })
  }

  /// Reads `stdout` to its end.
  fn read_all(stdout: &mut ChildStdout) -> io::Result<Vec<u8>> {
    let mut written: Vec<u8> = Vec::new();

    stdout.read_to_end(&mut written)?;

    Ok(written)
  }
}

impl Drop for GameHelpChild {
  fn drop(&mut self) {
    if matches!(self.child.try_wait(), Ok(None))
      && let Err(error) = self.child.kill().and_then(|()| self.child.wait().map(drop))
    {
      log::warn!("The game describing itself could not be stopped: {error}");
    }
  }
}
