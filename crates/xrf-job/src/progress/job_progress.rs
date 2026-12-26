use std::time::Duration;

use serde::Serialize;

use crate::progress::ProgressScope;

/// Snapshot of a running job, sent to its watcher.
///
/// It holds the whole active stack, so nested bars always match. It names no job, as the receiver knows which one it
/// asked about.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JobProgress {
  /// Active stack, outermost first; never empty in a reported snapshot.
  pub scopes: Vec<ProgressScope>,
  /// Time since the job started, on a monotonic clock; serialized as whole milliseconds.
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub duration: Duration,
  /// Name of what the job is working on now, or `None`. Parallel work leaves it empty, as each worker is on another
  /// entry.
  pub detail: Option<String>,
}
