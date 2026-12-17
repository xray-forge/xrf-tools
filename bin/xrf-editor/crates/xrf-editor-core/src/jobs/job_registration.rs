use std::fmt::{Debug, Display, Formatter, Result as FormatterResult};
use std::sync::Arc;

use serde::Serialize;
use uuid::Uuid;
use xrf_job::JobOutcome;

use crate::jobs::job_registry::JobRegistry;
use crate::jobs::job_result::JobResult;
use crate::tauri_result::TauriResult;

/// A registered job, and the leases it holds, for as long as this is alive.
pub(crate) struct JobRegistration {
  registry: Arc<JobRegistry>,
  id: Uuid,
  job_result: Option<JobResult>,
}

impl JobRegistration {
  /// The guard a registration hands back, its result unrecorded until the run says otherwise.
  pub(super) fn new(registry: Arc<JobRegistry>, id: Uuid) -> Self {
    Self {
      registry,
      id,
      job_result: None,
    }
  }

  /// Record how the job ended, before its leases are released.
  ///
  /// For a run with nothing to hand back. Where there is an answer, `conclude_with` keeps it.
  #[cfg(test)]
  pub(super) fn conclude(&mut self, outcome: JobOutcome, error: Option<String>) {
    self.job_result = Some(JobResult {
      outcome,
      error,
      value: None,
    });
  }

  /// Concludes the job as `answer` ended it and releases its leases, handing the answer on; `get_outcome` reads whether
  /// it is a cancelled run's.
  pub(super) fn settle<T: Serialize, E: Display>(
    mut self,
    answer: Result<T, E>,
    get_outcome: fn(&T) -> JobOutcome,
  ) -> TauriResult<T> {
    let answer: TauriResult<T> = answer.map_err(|error| error.to_string());
    let cancelled: bool = answer
      .as_ref()
      .is_ok_and(|value| get_outcome(value) == JobOutcome::Cancelled);

    self.conclude_with(&answer, cancelled);

    answer
  }

  /// Record the result a `Result` describes, which is what a command has in hand.
  pub(super) fn conclude_with<T: Serialize, E: Display>(&mut self, answer: &Result<T, E>, cancelled: bool) {
    self.job_result = Some(match answer {
      Ok(value) => JobResult {
        outcome: if cancelled {
          JobOutcome::Cancelled
        } else {
          JobOutcome::Completed
        },
        error: None,
        value: serde_json::to_value(value)
          .inspect_err(|error| log::warn!("Job answer was not retained: {error}"))
          .ok(),
      },
      Err(error) => JobResult {
        outcome: JobOutcome::Failed,
        error: Some(error.to_string()),
        value: None,
      },
    });
  }
}

impl Debug for JobRegistration {
  /// The identity and nothing else: the registry behind this is shared mutable state, and rendering it would mean
  /// taking a lock inside a formatter, which is how a diagnostic turns into a deadlock.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> FormatterResult {
    formatter.debug_struct("JobRegistration").field("id", &self.id).finish()
  }
}

impl Drop for JobRegistration {
  /// Releases the leases and retains the job, concluding it as failed where nobody said otherwise.
  fn drop(&mut self) {
    let job_result: JobResult = self.job_result.take().unwrap_or(JobResult {
      outcome: JobOutcome::Failed,
      error: None,
      value: None,
    });

    self.registry.finish(self.id, job_result);
  }
}
