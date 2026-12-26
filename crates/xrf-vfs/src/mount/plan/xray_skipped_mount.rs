use std::path::PathBuf;

/// Planned source that could not be opened, and the reason.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct XraySkippedMount {
  /// Host path of the source.
  pub path: PathBuf,
  /// Label from the plan, such as an `fsgame.ltx` alias.
  pub origin: String,
  /// Reason it could not be opened, for display.
  pub reason: String,
}
