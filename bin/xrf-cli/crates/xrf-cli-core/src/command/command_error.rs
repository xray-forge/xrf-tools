use std::error::Error;
use std::fmt::{Display, Formatter, Result as FmtResult};
use std::io::Error as IoError;

use xrf_error::XrfError;

/// Result of a command: nothing or `T` on success, or its failure.
pub type CommandResult<T = ()> = Result<T, CommandError>;

/// Failure of a CLI command, classified for the process exit code.
///
/// - `Execution` (exit code 1): the tool could not do its work, such as an IO or internal error.
/// - `CheckFailed` (exit code 3): a check judged its input invalid. Only checks return it, and an IO failure inside one
///   stays `Execution`, so a script can tell bad data from a bad environment.
///
/// Success is 0 and a clap usage error is 2. Commands never exit themselves: a command prints its findings, and the
/// application prints the single final line via [`Display`].
#[derive(Debug)]
pub enum CommandError {
  Execution(XrfError),
  CheckFailed { findings: usize },
}

impl CommandError {
  /// Creates the failure of a check that found `findings` defects.
  pub fn new_check_failed(findings: usize) -> Self {
    Self::CheckFailed { findings }
  }

  /// Returns the process exit code of the failure.
  pub const fn exit_code(&self) -> u8 {
    match self {
      Self::Execution(_) => 1,
      Self::CheckFailed { .. } => 3,
    }
  }

  /// Returns the failure without the terminal's `Error:` label, as a report carries it.
  pub fn message(&self) -> String {
    match self {
      Self::Execution(error) => error.to_string(),
      Self::CheckFailed { findings } => format!("Check failed: {findings} finding(s)"),
    }
  }
}

impl Display for CommandError {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
    match self {
      // A check verdict reads as a failure by itself; an execution failure needs the label.
      Self::Execution(_) => write!(formatter, "Error: {}", self.message()),
      Self::CheckFailed { .. } => formatter.write_str(&self.message()),
    }
  }
}

impl Error for CommandError {
  fn source(&self) -> Option<&(dyn Error + 'static)> {
    match self {
      Self::Execution(error) => Some(error),
      Self::CheckFailed { .. } => None,
    }
  }
}

impl From<XrfError> for CommandError {
  fn from(value: XrfError) -> Self {
    Self::Execution(value)
  }
}

impl From<IoError> for CommandError {
  fn from(value: IoError) -> Self {
    Self::Execution(value.into())
  }
}

impl From<serde_json::Error> for CommandError {
  fn from(value: serde_json::Error) -> Self {
    Self::Execution(XrfError::serialization(value.to_string()))
  }
}

// Only command tests parse in-process (`try_get_matches_from`); a real run exits through clap before its command runs.
impl From<clap::Error> for CommandError {
  fn from(value: clap::Error) -> Self {
    Self::Execution(XrfError::invalid(value.to_string()))
  }
}

#[cfg(test)]
mod tests {
  use xrf_error::XrfError;

  use super::CommandError;

  #[test]
  fn classifies_exit_codes() {
    assert_eq!(CommandError::from(XrfError::internal("boom")).exit_code(), 1);
    assert_eq!(CommandError::new_check_failed(3).exit_code(), 3);
  }

  #[test]
  fn renders_the_final_line_per_class() {
    assert_eq!(
      CommandError::from(XrfError::internal("boom")).to_string(),
      "Error: Internal error: boom"
    );
    assert_eq!(
      CommandError::new_check_failed(3).to_string(),
      "Check failed: 3 finding(s)"
    );
  }
}
