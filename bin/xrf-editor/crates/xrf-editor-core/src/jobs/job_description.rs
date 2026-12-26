use std::time::Duration;

use serde::Serialize;
use uuid::Uuid;
use xrf_job::{JobOutcome, JobProgress};

use crate::jobs::JobKind;
#[cfg(feature = "typescript-bindings")]
use crate::jobs::opaque_json::OpaqueJson;

/// Job in the listing, running or recently finished.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JobDescription {
  pub id: Uuid,
  /// Kind of work, named by the command that started the job.
  pub kind: JobKind,
  /// Destinations and exclusion group the job holds exclusively, which explain a refused start.
  pub lease_keys: Vec<String>,
  /// Request as the starting command described it; absent when it described nothing.
  #[cfg_attr(feature = "typescript-bindings", specta(type = Option<OpaqueJson>))]
  pub request: Option<serde_json::Value>,
  /// Whether cancellation was requested. The job can still be running, because it stops only at its next safe boundary.
  pub is_cancel_requested: bool,
  /// Progress of a running job, or the last state of a finished one; absent while the job is in no phase.
  pub progress: Option<JobProgress>,
  /// Outcome of the job; absent while it runs.
  pub outcome: Option<JobOutcome>,
  /// Reason of a failure, when the job gave one.
  pub error: Option<String>,
  /// Answer of the run; absent while the job runs and when it failed.
  #[cfg_attr(feature = "typescript-bindings", specta(type = Option<OpaqueJson>))]
  pub result: Option<serde_json::Value>,
  /// Run time of the job as the registry measured it, in milliseconds.
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub duration: Duration,
  /// Start time, in milliseconds since the Unix epoch.
  pub started_at: u64,
}
