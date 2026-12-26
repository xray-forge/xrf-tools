use std::num::NonZeroUsize;

use serde::Serialize;
use xrf_job::ExecutionPlan;

/// Worker count a run was bounded to.
///
/// It is not named `jobs`, because a job in this workspace is a tracked unit of work with progress and cancellation.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CommandExecution {
  workers: NonZeroUsize,
}

impl From<&ExecutionPlan> for CommandExecution {
  fn from(plan: &ExecutionPlan) -> Self {
    Self {
      workers: plan.get_workers(),
    }
  }
}
