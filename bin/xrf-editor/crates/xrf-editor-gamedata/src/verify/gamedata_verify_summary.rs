use std::time::Duration;

use serde::Serialize;
use xray_gamedata::{
  GamedataProject, GamedataProjectReadOptions, GamedataProjectVerifyOptions, GamedataVerificationReport,
  GamedataVerificationType,
};
use xrf_editor_core::TauriResult;
use xrf_editor_core::jobs::JobPhase;
use xrf_error::{XrfError, XrfResult};
use xrf_job::{JobHandle, JobOutcome, JobScope};
use xrf_report::Status;

use crate::request::GamedataVerifyRequest;
use crate::verify::GamedataCheckSummary;

/// Result of a gamedata verification.
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct GamedataVerifySummary {
  /// Whether every selected check finished, or the run was cancelled.
  pub outcome: JobOutcome,
  /// Combined verdict of the checks that ran.
  pub status: Status,
  pub checks: Vec<GamedataCheckSummary>,
  #[serde(with = "xrf_units::duration_ms")]
  #[cfg_attr(feature = "typescript-bindings", specta(type = u64))]
  pub duration: Duration,
}

impl GamedataVerifySummary {
  /// Opens the project of `request` and runs its checks under `job`. A cancel returns a cancelled summary rather than
  /// an error.
  ///
  /// # Errors
  ///
  /// Returns an error when the project cannot be opened or verified.
  pub fn run(request: GamedataVerifyRequest, job: &JobHandle) -> TauriResult<Self> {
    // todo: Return each check's findings (rule, subject, message), capped per check, so the verifier page can list
    //  them rather than their count alone.
    match Self::verify(request, job) {
      Ok(report) => Ok(Self::of(&report, job.elapsed())),
      Err(XrfError::Cancelled { .. }) => Ok(Self::cancelled(job.elapsed())),
      Err(error) => Err(error.into()),
    }
  }

  /// Creates the summary of a finished report.
  pub fn of(report: &GamedataVerificationReport, elapsed: Duration) -> Self {
    Self {
      outcome: report.get_outcome(),
      status: report.get_status(),
      checks: report.get_checks().iter().map(GamedataCheckSummary::of).collect(),
      duration: elapsed,
    }
  }

  /// Creates the summary of a run cancelled before it reported anything.
  pub fn cancelled(elapsed: Duration) -> Self {
    Self {
      outcome: JobOutcome::Cancelled,
      status: Status::Incomplete,
      checks: Vec::new(),
      duration: elapsed,
    }
  }

  fn verify(request: GamedataVerifyRequest, job: &JobHandle) -> XrfResult<GamedataVerificationReport> {
    job.check_cancelled()?;

    let project: GamedataProject = {
      let _opening: JobScope = job.enter(JobPhase::PREPARE, None);

      job.check_cancelled()?;

      GamedataProject::open(&GamedataProjectReadOptions {
        engine: request.engine,
        root: request.root,
        is_strict: request.is_strict,
        ..Default::default()
      })?
    };

    job.check_cancelled()?;

    project.verify(&GamedataProjectVerifyOptions {
      is_strict: request.is_strict,
      checks: request.checks.unwrap_or_else(GamedataVerificationType::get_all),
      job: job.clone(),
      ..Default::default()
    })
  }
}

#[cfg(test)]
mod tests {
  use std::path::PathBuf;
  use std::sync::{Arc, Mutex};
  use std::time::Duration;

  use xray_gamedata::GamedataVerificationType;
  use xrf_editor_core::jobs::JobPhase;
  use xrf_job::{JobHandle, JobOutcome, JobProgress, ProgressSink};
  use xrf_report::Status;
  use xrf_testing::GeneratedResources;

  use crate::request::GamedataVerifyRequest;
  use crate::verify::GamedataVerifySummary;

  struct CancelAtPhase {
    job: Mutex<Option<JobHandle>>,
    phase: &'static str,
    completed: Option<u64>,
  }

  impl ProgressSink for CancelAtPhase {
    fn report(&self, progress: &JobProgress) {
      if progress
        .scopes
        .iter()
        .any(|scope| scope.id == self.phase && self.completed.is_none_or(|count| scope.completed == count))
        && let Some(job) = self.job.lock().expect("test job lock").take()
      {
        job.cancel();
      }
    }
  }

  fn request(root: PathBuf) -> GamedataVerifyRequest {
    GamedataVerifyRequest {
      checks: Some(vec![GamedataVerificationType::Scripts]),
      engine: xrf_engine_target::XrayEngineChoice::Vanilla,
      is_strict: false,
      root,
    }
  }

  #[test]
  fn a_queued_cancel_does_not_open_the_project() {
    let job = JobHandle::inert();
    job.cancel();
    let summary = GamedataVerifySummary::run(request(PathBuf::new()), &job)
      .expect("cancellation is a result, not an invalid-root failure");

    assert_eq!(summary.outcome, JobOutcome::Cancelled);
    assert_eq!(summary.status, Status::Incomplete);
    assert!(summary.checks.is_empty());
  }

  #[test]
  fn cancelling_while_the_project_opens_skips_the_read() {
    let sink = Arc::new(CancelAtPhase {
      job: Mutex::new(None),
      phase: JobPhase::PREPARE,
      completed: None,
    });
    let job = JobHandle::new(Arc::<CancelAtPhase>::clone(&sink));
    *sink.job.lock().expect("test job lock") = Some(job.clone());

    let summary =
      GamedataVerifySummary::run(request(PathBuf::new()), &job).expect("cancellation skips the invalid root");

    assert_eq!(summary.outcome, JobOutcome::Cancelled);
    assert!(summary.checks.is_empty());
  }

  #[test]
  fn a_cancel_after_the_last_check_keeps_the_completed_result() {
    let root = GeneratedResources::path("gamedata_job/late_cancel");
    xrf_fs::create_dir_all(root.join("configs")).expect("configs directory");
    xrf_fs::write(root.join("configs/system.ltx"), "[system]\nversion = 1\n").expect("system config");
    let sink = Arc::new(CancelAtPhase {
      job: Mutex::new(None),
      phase: "checks",
      completed: Some(1),
    });
    // The sink receives only phase changes. The last snapshot arrives when the completed check scope drops.
    let job = JobHandle::with_interval(Arc::<CancelAtPhase>::clone(&sink), Duration::MAX);
    *sink.job.lock().expect("test job lock") = Some(job.clone());

    let summary = GamedataVerifySummary::run(request(root), &job).expect("verification finishes");

    assert!(job.is_cancelled());
    assert_eq!(summary.outcome, JobOutcome::Completed);
    // Coverage and collisions always run first, before the selected check.
    assert!(
      summary
        .checks
        .iter()
        .any(|check| check.check == GamedataVerificationType::Scripts)
    );
  }
}
