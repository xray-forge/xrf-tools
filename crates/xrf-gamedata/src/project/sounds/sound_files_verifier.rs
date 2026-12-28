use xray_sound::SoundFile;
use xrf_error::XrfResult;
use xrf_report::Finding;

use crate::project::gamedata_asset_sweep::GamedataAssetSweep;
use crate::project::gamedata_asset_sweep_outcome::GamedataAssetSweepOutcome;
use crate::project::gamedata_finding_factory::GamedataFindingFactory;
use crate::project::gamedata_project::GamedataProject;
use crate::project::gamedata_project_verify_options::GamedataProjectVerifyOptions;
use crate::project::gamedata_verification_rule::GamedataVerificationRule;
use crate::project::sounds::sound_files_verification_result::GamedataSoundFilesVerificationResult;

pub(crate) struct SoundFilesVerifier<'a> {
  options: &'a GamedataProjectVerifyOptions,
  project: &'a GamedataProject,
  sound_paths: &'a [String],
}

impl<'a> SoundFilesVerifier<'a> {
  pub(crate) fn new(
    project: &'a GamedataProject,
    options: &'a GamedataProjectVerifyOptions,
    sound_paths: &'a [String],
  ) -> Self {
    Self {
      options,
      project,
      sound_paths,
    }
  }

  pub(crate) fn verify(&self) -> XrfResult<GamedataSoundFilesVerificationResult> {
    self.options.job.check_cancelled()?;

    let outcome: GamedataAssetSweepOutcome = GamedataAssetSweep::new(self.options)
      .run(self.sound_paths, |path| self.verify_sound(path).into_iter().collect())?;

    self.options.job.check_cancelled()?;

    Ok(GamedataSoundFilesVerificationResult {
      checked_sounds_count: outcome.checked_count,
      invalid_sounds_count: outcome.invalid_count,
      findings: outcome.findings,
    })
  }

  /// Returns a finding when a sound does not decode. Reads through the VFS, so archived sounds are decoded too.
  fn verify_sound(&self, path: &str) -> Option<Finding> {
    let error = self
      .project
      .read_bytes(path)
      .and_then(|bytes| {
        if self.options.is_strict {
          SoundFile::read_strictly_from_bytes(&bytes)
        } else {
          SoundFile::read_from_bytes(&bytes)
        }
      })
      .err()?;

    Some(GamedataFindingFactory::for_asset(
      GamedataVerificationRule::SoundsFiles,
      path,
      error.to_string(),
    ))
  }
}
