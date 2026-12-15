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

/// Game started as the bridge's child to describe itself, `xrf-game help --json`, which answers before anything of a
/// run starts: its description on standard output, read whole on a thread of its own so a full pipe never holds it,
/// and nothing else piped. Dropping it while it runs kills it.
pub(crate) struct GameHelpChild {
  /// Game process.
  child: Child,
  /// Its standard output, read whole.
  output: Receiver<io::Result<Vec<u8>>>,
}

impl GameHelpChild {
  /// Time the game gets to describe itself: the process's own start, which loads its libraries, and a description.
  pub(crate) const WAIT: Duration = Duration::from_secs(30);

  /// The words the game describes itself by.
  const ARGUMENTS: [&'static str; 2] = ["help", "--json"];

  /// Runs `executable` describing itself and reads its description, waiting up to `within`.
  ///
  /// # Errors
  ///
  /// Refuses, saying why, a game that cannot start, does not answer within `within` (it is stopped), exits otherwise
  /// than with 0, or writes no description this bridge reads (`GameDescribed::read`).
  pub(crate) fn describe(executable: &Path, within: Duration) -> Result<GameDescription, String> {
    let mut game: Self = Self::start(executable)?;
    let said: String = format!("'{} {}'", executable.display(), Self::ARGUMENTS.join(" "));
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

  /// Starts `executable` describing itself, its output read on a thread of its own.
  ///
  /// # Errors
  ///
  /// Refuses a game that cannot start.
  fn start(executable: &Path) -> Result<Self, String> {
    let mut child: Child = Command::new(executable)
      .args(Self::ARGUMENTS)
      .stdin(Stdio::null())
      .stdout(Stdio::piped())
      .stderr(Stdio::null())
      .spawn()
      .map_err(|error| format!("{} cannot start: {error}", executable.display()))?;
    let Some(mut stdout) = child.stdout.take() else {
      return Err(String::from("the game's output is not piped"));
    };
    let (sender, output) = mpsc::channel::<io::Result<Vec<u8>>>();

    thread::Builder::new()
      .name(String::from("xrf-game-mcp-help"))
      .spawn(move || {
        let _ = sender.send(Self::read_all(&mut stdout));
      })
      .map_err(|error| format!("the game's output cannot be read: {error}"))?;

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
