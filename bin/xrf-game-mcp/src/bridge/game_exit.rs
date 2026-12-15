use std::process::{Child, ExitStatus};
use std::time::{Duration, Instant};
use std::{fmt, thread};

use xrf_error::XrfResult;
use xrf_game_wire::GameLaunch;

/// Exit of a bridge-started game, with its code when the system gives one.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct GameExit {
  /// Exit code; `None` when a signal ended it.
  pub(crate) code: Option<i32>,
}

impl GameExit {
  /// Exit poll interval.
  const POLL: Duration = Duration::from_millis(50);

  /// Creates the exit from `status`.
  pub(crate) fn of(status: ExitStatus) -> Self {
    Self { code: status.code() }
  }

  /// Returns whether the game refused its command line before anything of a run started
  /// ([`GameLaunch::USAGE_EXIT_CODE`]).
  pub(crate) fn is_start_refused(self) -> bool {
    self.code == Some(i32::from(GameLaunch::USAGE_EXIT_CODE))
  }

  /// Waits up to `within` for `child` to exit, polling, returning how; `None` if it still runs then.
  ///
  /// # Errors
  ///
  /// Returns an error when the system cannot say whether it exited.
  pub(crate) fn wait(child: &mut Child, within: Duration) -> XrfResult<Option<Self>> {
    let deadline: Instant = Instant::now() + within;

    loop {
      if let Some(status) = child.try_wait()? {
        return Ok(Some(Self::of(status)));
      }

      if Instant::now() >= deadline {
        return Ok(None);
      }

      thread::sleep(Self::POLL);
    }
  }
}

impl fmt::Display for GameExit {
  /// Formats `exit code 101` for an unwound panic; Windows statuses above `i32::MAX`, such as an abort's `0xC0000409`,
  /// in hexadecimal.
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self.code {
      Some(code) if code < 0 => write!(formatter, "exit code {:#010X}", u32::from_ne_bytes(code.to_ne_bytes())),
      Some(code) => write!(formatter, "exit code {code}"),
      None => formatter.write_str("no exit code, ended by a signal"),
    }
  }
}
