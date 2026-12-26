use std::fmt::{Debug, Display, Formatter, Result as FormatterResult};
use std::sync::Arc;

use serde::Serialize;
use uuid::Uuid;
use xrf_job::JobOutcome;

use crate::jobs::job_registry::JobRegistry;
use crate::jobs::job_result::JobResult;
use crate::tauri_result::TauriResult;

/// Registered job, which holds its leases until this is dropped.
pub(crate) struct JobRegistration {
  registry: Arc<JobRegistry>,
  id: Uuid,
  job_result: Option<JobResult>,
}

impl JobRegistration {
  /// Creates the guard of a registered job, with no result recorded yet.
  pub(super) fn new(registry: Arc<JobRegistry>, id: Uuid) -> Self {
    Self {
      registry,
      id,
      job_result: None,
    }
  }

  #[cfg(test)]
  pub(super) fn conclude(&mut self, outcome: JobOutcome, error: Option<String>) {
    self.job_result = Some(JobResult {
      outcome,
      error,
      value: None,
    });
  }

  /// Records `answer` as the job's result, releases its leases and returns the answer. `get_outcome` tells whether a
  /// successful answer is from a cancelled run.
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

  /// Records the outcome of `answer`, keeping its value or error for the listing.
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
  /// Formats the identity alone: printing the registry would lock it inside a formatter and could deadlock.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> FormatterResult {
    formatter.debug_struct("JobRegistration").field("id", &self.id).finish()
  }
}

impl Drop for JobRegistration {
  /// Releases the leases and lists the job as finished, or as failed when no result was recorded.
  fn drop(&mut self) {
    let job_result: JobResult = self.job_result.take().unwrap_or(JobResult {
      outcome: JobOutcome::Failed,
      error: None,
      value: None,
    });

    self.registry.finish(self.id, job_result);
  }
}
