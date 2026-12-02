use serde_json::Value;
use xrf_job::JobOutcome;

/// How a job ended, as the run itself reported it.
pub(super) struct JobResult {
  pub(super) outcome: JobOutcome,
  pub(super) error: Option<String>,
  /// What the run answered, serialized by the command that knows its type and never read here.
  pub(super) value: Option<Value>,
}
