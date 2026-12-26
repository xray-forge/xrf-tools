use serde_json::Value;
use xrf_job::JobOutcome;

/// End of a job as its run reported it.
pub(super) struct JobResult {
  pub(super) outcome: JobOutcome,
  pub(super) error: Option<String>,
  /// Serialized answer of the run, which the registry never reads.
  pub(super) value: Option<Value>,
}
