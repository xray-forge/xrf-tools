use std::time::{Duration, Instant};

use xrf_error::XrfResult;
use xrf_report::Finding;
use xrf_vfs::{XrayOutsideEntries, XraySkippedMount};

use crate::project::coverage::verify_coverage_result::GamedataCoverageVerificationResult;
use crate::project::gamedata_check::GamedataCheck;
use crate::project::gamedata_finding_factory::GamedataFindingFactory;
use crate::project::gamedata_project::GamedataProject;
use crate::project::gamedata_project_verify_options::GamedataProjectVerifyOptions;
use crate::project::gamedata_verification_rule::GamedataVerificationRule;

/// Judges whether the run saw everything the project declared, which no content check can tell.
///
/// Mounting tolerates a source it cannot open so one corrupt volume does not cost a tool the rest of an installation.
/// That tolerance is only honest while it is visible: every count below is measured over what actually mounted, so a
/// skipped source turns its assets into missing content or into nothing at all. This is where the record mounting kept
/// becomes a verdict, beside the selection rather than inside it — folding it into a content check would let
/// `--checks ltx` return success over an installation whose whole archive set went unread.
///
/// Reports sources a plan named and then failed to open, and archived files a volume registers outside the gamedata
/// directory, which mounted but answer no lookup. An `fsgame.ltx` alias omitted during planning is not the same fact: a
/// real installation declares some thirty-five aliases, of which around ten are ever mounted, and the rest resolve
/// inside the gamedata root already mounted or name writable state that was never an asset source.
pub(crate) struct CoverageVerifier<'a> {
  options: &'a GamedataProjectVerifyOptions,
  project: &'a GamedataProject,
}

impl<'a> GamedataCheck<'a> for CoverageVerifier<'a> {
  type Result = GamedataCoverageVerificationResult;

  fn new(project: &'a GamedataProject, options: &'a GamedataProjectVerifyOptions) -> Self {
    Self { options, project }
  }

  fn verify(&self) -> XrfResult<GamedataCoverageVerificationResult> {
    self.options.job.check_cancelled()?;

    let started_at: Instant = Instant::now();
    let skipped: &[XraySkippedMount] = self.project.skipped_mounts();
    let outside: Vec<XrayOutsideEntries> = self.project.outside_entries();

    // Findings rather than a count, and reported before any other check, because an unopened source changes how every
    // other check's counts must be read.
    let findings: Vec<Finding> = skipped
      .iter()
      .map(Self::skipped_mount_finding)
      .chain(outside.iter().map(Self::outside_entries_finding))
      .take_while(|_| !self.options.job.is_cancelled())
      .collect();

    self.options.job.check_cancelled()?;

    let duration: Duration = started_at.elapsed();

    Ok(GamedataCoverageVerificationResult {
      duration,
      skipped_mounts_count: skipped.len(),
      outside_entries_count: outside.iter().map(|volume| volume.count).sum(),
      findings,
    })
  }
}

impl CoverageVerifier<'_> {
  /// Names the source path as the subject and both how it was declared and why it failed in the message.
  ///
  /// All three, because a reader acting on this needs the alias to find the declaration, the path to find the source, and
  /// the reason to know whether to repair it or drop it.
  fn skipped_mount_finding(skipped: &XraySkippedMount) -> Finding {
    GamedataFindingFactory::for_asset(
      GamedataVerificationRule::CoverageSkippedMount,
      &skipped.path,
      format!(
        "Declared source '{}' could not be opened, so no result covers it: {}",
        skipped.origin, skipped.reason
      ),
    )
  }

  /// Names the volume as the subject, and how many of its files register outside gamedata and under what.
  fn outside_entries_finding(outside: &XrayOutsideEntries) -> Finding {
    GamedataFindingFactory::for_asset(
      GamedataVerificationRule::CoverageOutsideGamedata,
      &outside.volume,
      format!(
        "{} file(s) of this volume register outside gamedata, under {}, so no result covers them",
        outside.count,
        outside.directories.join(", ")
      ),
    )
  }
}
