use std::fmt;
use std::process::ExitStatus;

/// Exit of a bridge-started game, with its code when the system gives one.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct GameExit {
  /// Exit code; `None` when a signal ended it.
  pub(crate) code: Option<i32>,
}

impl GameExit {
  /// Creates the exit from `status`.
  pub(crate) fn of(status: ExitStatus) -> Self {
    Self { code: status.code() }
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
