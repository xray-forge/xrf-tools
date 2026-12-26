use std::path::PathBuf;

/// Destination of a run's JSON report.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ReportDestination {
  /// No report was requested.
  None,
  /// One JSON document on stdout.
  Stdout,
  /// One JSON document at the given path, written after the run.
  File(PathBuf),
}

impl ReportDestination {
  /// Returns whether a report was requested.
  pub const fn is_requested(&self) -> bool {
    !matches!(self, Self::None)
  }

  /// Returns whether stdout is free for human-facing results.
  pub const fn is_stdout_available(&self) -> bool {
    !matches!(self, Self::Stdout)
  }
}
