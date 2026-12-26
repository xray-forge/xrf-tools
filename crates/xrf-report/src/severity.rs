use std::fmt::{Display, Formatter};

use serde::Serialize;

/// Severity of a finding, chosen by the producer that knows what the defect costs.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
  /// Fails its check: the engine asserts on the defect or refuses it, or the file does not read.
  Failure,
  /// Fails its check only in a strict run: the consumer works around the defect, shows less, or never reaches it.
  Warning,
}

impl Display for Severity {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
    formatter.write_str(match self {
      Self::Failure => "failure",
      Self::Warning => "warning",
    })
  }
}
