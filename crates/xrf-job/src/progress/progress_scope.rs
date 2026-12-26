use serde::Serialize;

use crate::progress::ProgressUnit;

/// One scope of a reported snapshot.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgressScope {
  /// Stable name of the phase, declared as a constant beside the operation that enters it.
  pub id: String,
  pub completed: u64,
  /// Units expected, or `None` when they cannot be counted ahead.
  pub total: Option<u64>,
  pub unit: ProgressUnit,
}
