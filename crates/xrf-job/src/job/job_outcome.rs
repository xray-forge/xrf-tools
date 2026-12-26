use serde::{Deserialize, Serialize};

/// End state of a job, held by the operation's own result type.
///
/// A cancelled operation returns its normal result, so the caller learns which files were written. The counts of a
/// `Cancelled` result describe the work done before the stop, not a finished total.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum JobOutcome {
  /// The operation ran to the end of its work.
  #[default]
  Completed,
  /// The operation stopped at a safe boundary because it was asked to.
  Cancelled,
  /// The run ended in an error or a panic. Only the host records it, as a failed operation returns its error instead.
  Failed,
}
