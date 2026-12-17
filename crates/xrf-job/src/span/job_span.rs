use std::time::Duration;

use serde::Serialize;

/// A named stretch of a job's work and when it ran, by the job's own clock: a span, as a trace records one.
///
/// Spans run beside each other where the work does, so a job's spans may add up to more than the job.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JobSpan {
  pub name: String,
  /// When it started, from the job's start.
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub start: Duration,
  /// How long it ran.
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub duration: Duration,
}
