use std::time::{Duration, Instant};

use xrf_error::XrfResult;
use xrf_report::Finding;
use xrf_vfs::XrayPathCollision;

use crate::project::collisions::verify_collisions_result::GamedataCollisionsVerificationResult;
use crate::project::gamedata_check::GamedataCheck;
use crate::project::gamedata_finding_factory::GamedataFindingFactory;
use crate::project::gamedata_project::GamedataProject;
use crate::project::gamedata_project_verify_options::GamedataProjectVerifyOptions;
use crate::project::gamedata_verification_rule::GamedataVerificationRule;

/// Collisions check: reports files that share one engine identity within a source, all but one of which the engine
/// cannot load. It always runs, so no selection of checks can hide an unreachable file.
pub(crate) struct CollisionsVerifier<'a> {
  options: &'a GamedataProjectVerifyOptions,
  project: &'a GamedataProject,
}

impl<'a> GamedataCheck<'a> for CollisionsVerifier<'a> {
  type Result = GamedataCollisionsVerificationResult;

  fn new(project: &'a GamedataProject, options: &'a GamedataProjectVerifyOptions) -> Self {
    Self { options, project }
  }

  fn verify(&self) -> XrfResult<GamedataCollisionsVerificationResult> {
    self.options.job.check_cancelled()?;

    let started_at: Instant = Instant::now();
    let collisions: Vec<XrayPathCollision> = self.project.collisions();

    let findings: Vec<Finding> = collisions
      .iter()
      .take_while(|_| !self.options.job.is_cancelled())
      .map(Self::path_collision_finding)
      .collect();

    self.options.job.check_cancelled()?;

    let duration: Duration = started_at.elapsed();

    Ok(GamedataCollisionsVerificationResult {
      duration,
      unreachable_files_count: collisions.len(),
      findings,
    })
  }
}

impl CollisionsVerifier<'_> {
  /// Creates a finding about the claimed identity, with both files in the message, since fixing it takes knowing which
  /// one the source uses. Paths are formatted the same on every platform.
  fn path_collision_finding(collision: &XrayPathCollision) -> Finding {
    GamedataFindingFactory::for_asset(
      GamedataVerificationRule::CollisionsUnreachable,
      collision.logical_path.as_str(),
      format!(
        "File '{}' cannot be reached, '{}' claims this path",
        collision.unreachable.to_portable_string(),
        collision.kept.to_portable_string()
      ),
    )
  }
}
