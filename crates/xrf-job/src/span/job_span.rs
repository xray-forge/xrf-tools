use std::time::Duration;

use serde::Serialize;

/// Named, timed part of a job's work, measured on the job's clock.
///
/// Spans of parallel work overlap, so they may add up to more than the job.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JobSpan {
  pub name: String,
  /// Time from the job's start; serialized as whole milliseconds.
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub start: Duration,
  /// Length of the span; serialized as whole milliseconds.
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub duration: Duration,
}
