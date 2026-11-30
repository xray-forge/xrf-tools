use std::fmt;
use std::process::ExitStatus;

/// How a game the bridge started exited: its exit code where the system gives one.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct GameExit {
  /// The exit code, none where a signal ended it.
  pub(crate) code: Option<i32>,
}

impl GameExit {
  /// The exit `status` says.
  pub(crate) fn of(status: ExitStatus) -> Self {
    Self { code: status.code() }
  }
}

impl fmt::Display for GameExit {
  /// `exit code 101` for a panic that unwound out of `main`; a Windows status past `i32::MAX`, as an abort's
  /// `0xC0000409`, in hexadecimal as the system names it.
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self.code {
      Some(code) if code < 0 => write!(formatter, "exit code {:#010X}", u32::from_ne_bytes(code.to_ne_bytes())),
      Some(code) => write!(formatter, "exit code {code}"),
      None => formatter.write_str("no exit code, ended by a signal"),
    }
  }
}
