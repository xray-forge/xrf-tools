use std::time::Instant;

use xrf_error::{XrfError, XrfResult};
use xrf_job::parallel::prelude::*;
use xrf_job::{JobOutcome, JobScope};

use crate::project::events::GamedataEvent;
use crate::project::gamedata_check_schedule::GamedataCheckSchedule;
use crate::project::gamedata_project::GamedataProject;
use crate::project::gamedata_project_verify_options::GamedataProjectVerifyOptions;
use crate::project::gamedata_verification_check_report::GamedataVerificationCheckReport;
use crate::project::gamedata_verification_report::GamedataVerificationReport;
use crate::project::gamedata_verification_type::GamedataVerificationType;

/// Checks run at once in a followed run.
const CHECK_WINDOW: usize = 6;

/// Name of the progress phase that covers the selected checks.
pub(crate) const PHASE_CHECKS: &str = "checks";

impl GamedataProject {
  pub fn verify(&self, options: &GamedataProjectVerifyOptions) -> XrfResult<GamedataVerificationReport> {
    let checks: Vec<GamedataVerificationType> = options.selected_checks();

    if checks.is_empty() {
      return Err(XrfError::invalid("No gamedata checks to perform provided"));
    }

    options.emit(GamedataEvent::Started {
      root: self.root(),
      checks: &checks,
    });

    let started_at: Instant = Instant::now();
    let mut result: GamedataVerificationReport = GamedataVerificationReport::default();

    // Run first and outside the progress scope: mounting already decided both, and a caller cannot select them.
    for always_run in [GamedataVerificationType::Coverage, GamedataVerificationType::Collisions] {
      let report: GamedataVerificationCheckReport = always_run.run(self, options);

      options.emit(GamedataEvent::CheckFinished { report: &report });
      result.add_report(report);
    }

    // One level over the selected checks, advanced once per finished check. A check running alone nests its own levels
    // in it, such as `checks 0/1` above `verify 400/2000`. Concurrent checks report to handles without a sink, since
    // one stack would show them as nested and their details would replace the list of running checks.
    let verifying: JobScope = options.job.enter(PHASE_CHECKS, Some(checks.len() as u64));

    // Checks run together, since many of them are serial and would add their time to the parallel ones.
    //
    // Reports are emitted in selection order once a wave is done, so the output does not depend on scheduling.
    let schedule: GamedataCheckSchedule = GamedataCheckSchedule::default();

    // Waves only make output appear sooner, at the cost of a slower sweep, so an unfollowed run has a single one.
    let window: usize = if options.is_followed {
      CHECK_WINDOW
    } else {
      checks.len()
    };

    // Sequential on purpose: each wave finishes and emits its reports before the next one starts.
    let mut reports: Vec<Option<GamedataVerificationCheckReport>> = Vec::with_capacity(checks.len());

    for (wave, released_together) in checks.chunks(window).enumerate() {
      let is_alone: bool = released_together.len() == 1;
      let mut released: Vec<Option<GamedataVerificationCheckReport>> = released_together
        .par_iter()
        .enumerate()
        .map(|(offset, check)| {
          let index: usize = wave * window + offset;

          // No check starts after cancellation; running checks stop by themselves.
          if options.job.is_cancelled() {
            return None;
          }

          schedule.enter(&options.job, index, *check);

          let report: GamedataVerificationCheckReport = check.run(
            self,
            &GamedataProjectVerifyOptions {
              job: if is_alone {
                options.job.clone()
              } else {
                options.job.without_progress()
              },
              ..options.clone()
            },
          );

          schedule.leave(&options.job, index);
          verifying.advance();

          Some(report)
        })
        .collect();

      for report in released.iter().flatten() {
        options.emit(GamedataEvent::CheckFinished { report });
      }

      reports.append(&mut released);
    }

    // In selection order, whatever order the checks finished in.
    if reports.iter().any(Option::is_none) {
      result.set_outcome(JobOutcome::Cancelled);
    }

    for report in reports.into_iter().flatten() {
      result.add_report(report);
    }

    options.job.set_detail(None);

    result.set_duration(started_at.elapsed());

    Ok(result)
  }
}

#[cfg(test)]
mod tests {
  use std::path::PathBuf;
  use std::sync::{Arc, Mutex};

  use xrf_ltx_project::LtxProject;
  use xrf_vfs::{XraySearch, XrayVfs};

  use super::GamedataProject;
  use crate::project::events::GamedataEvent;
  use crate::project::gamedata_project_verify_options::GamedataProjectVerifyOptions;
  use crate::project::gamedata_verification_check_report::GamedataVerificationCheckReport;
  use crate::project::gamedata_verification_status::GamedataVerificationStatus;
  use crate::project::gamedata_verification_type::GamedataVerificationType;

  fn empty_project() -> GamedataProject {
    GamedataProject {
      dialog_partners: std::sync::OnceLock::new(),
      engine: xrf_engine_target::XrayEngineResolution::named(xrf_engine_target::XrayEngine::Vanilla),
      ltx_project: LtxProject::empty(PathBuf::new()),
      root: PathBuf::new(),
      search: XraySearch::new(XrayVfs::new()),
    }
  }

  #[test]
  fn every_check_accepts_cancellation_before_reading_its_inputs() {
    let project = empty_project();
    let options = GamedataProjectVerifyOptions::default();
    options.job.cancel();

    for check in GamedataVerificationType::ALL {
      let report = check.run(&project, &options);

      assert_eq!(report.get_status(), GamedataVerificationStatus::Incomplete, "{check}");
      assert!(
        report.get_findings().is_empty(),
        "{check} read missing inputs despite cancellation"
      );
    }
  }

  #[test]
  fn hands_out_each_finished_check_in_report_order() {
    let project: GamedataProject = empty_project();
    let heard: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let recorded: Arc<Mutex<Vec<String>>> = Arc::clone(&heard);
    let options: GamedataProjectVerifyOptions = GamedataProjectVerifyOptions {
      checks: vec![GamedataVerificationType::Levels, GamedataVerificationType::Spawns],
      listener: Some(Arc::new(move |event: &GamedataEvent<'_>| {
        recorded.lock().expect("record").push(match event {
          GamedataEvent::Started { checks, .. } => format!("started {}", checks.len()),
          GamedataEvent::CheckFinished { report } => report.get_verification_type().to_string(),
        });
      })),
      ..Default::default()
    };

    let report = project.verify(&options).expect("Expected verification to complete");
    let reported: Vec<String> = report
      .get_checks()
      .iter()
      .map(|check| check.get_verification_type().to_string())
      .collect();

    assert_eq!(heard.lock().expect("heard")[0], "started 2");
    assert_eq!(heard.lock().expect("heard")[1..], reported);
  }

  #[test]
  fn runs_each_selected_check_once_in_request_order() {
    let project: GamedataProject = empty_project();
    let options: GamedataProjectVerifyOptions = GamedataProjectVerifyOptions {
      checks: vec![GamedataVerificationType::Levels, GamedataVerificationType::Levels],
      ..Default::default()
    };

    let report = project
      .verify(&options)
      .expect("Expected level verification to complete");

    // Both always-run checks, then the selection without duplicates.
    assert_eq!(
      report
        .get_checks()
        .iter()
        .map(GamedataVerificationCheckReport::get_verification_type)
        .collect::<Vec<_>>(),
      vec![
        GamedataVerificationType::Coverage,
        GamedataVerificationType::Collisions,
        GamedataVerificationType::Levels,
      ]
    );
    // Without a spawn file the level roster is unknown, so nothing is checked, and neither always-run check has a
    // finding.
    assert_eq!(report.get_status(), GamedataVerificationStatus::Skipped);
  }
}
