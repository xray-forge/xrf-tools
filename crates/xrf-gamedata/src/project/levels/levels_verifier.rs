use std::sync::Arc;
use std::time::Instant;

use xray_gamemtl::GameMtlFile;
use xray_shaders::ShaderLibraryFile;
use xrf_collections::BTreeSet;
use xrf_error::XrfResult;
use xrf_report::Finding;

use crate::project::gamedata_check::GamedataCheck;
use crate::project::gamedata_finding_factory::GamedataFindingFactory;
use crate::project::gamedata_project::GamedataProject;
use crate::project::gamedata_project_verify_options::GamedataProjectVerifyOptions;
use crate::project::levels::level_binaries_outcome::LevelBinariesOutcome;
use crate::project::levels::level_binaries_verifier::LevelBinariesVerifier;
use crate::project::levels::level_bundle::LevelBundle;
use crate::project::levels::level_manifest_verifier::LevelManifestVerifier;
use crate::project::levels::level_reconciliation_verifier::LevelReconciliationVerifier;
use crate::project::levels::level_references_outcome::LevelReferencesOutcome;
use crate::project::levels::level_references_verifier::LevelReferencesVerifier;
use crate::project::levels::level_roster::LevelRoster;
use crate::project::levels::verify_levels_result::GamedataLevelsVerificationResult;

pub(crate) struct LevelsVerifier<'a> {
  options: &'a GamedataProjectVerifyOptions,
  project: &'a GamedataProject,
}

impl<'a> GamedataCheck<'a> for LevelsVerifier<'a> {
  type Result = GamedataLevelsVerificationResult;

  fn new(project: &'a GamedataProject, options: &'a GamedataProjectVerifyOptions) -> Self {
    Self { options, project }
  }

  fn verify(&self) -> XrfResult<GamedataLevelsVerificationResult> {
    self.options.job.check_cancelled()?;

    let started_at: Instant = Instant::now();
    let mut roster: LevelRoster = LevelRoster::read(self.project, &self.options.job)?;

    if !roster.has_source() {
      return Ok(GamedataLevelsVerificationResult::skipped(started_at.elapsed()));
    }

    let reconciliation: LevelReconciliationVerifier<'_> = LevelReconciliationVerifier::new(self.project, self.options);
    let bundles: BTreeSet<String> = reconciliation.bundle_names()?;

    let mut findings: Vec<Finding> = std::mem::take(&mut roster.findings);

    findings.extend(reconciliation.verify(&roster, &bundles)?);

    let shader_library: Option<Arc<ShaderLibraryFile>> = LevelReferencesVerifier::read_library(self.project);
    let game_materials: Option<Arc<GameMtlFile>> = self.project.game_materials().ok();

    let mut checked_references_count: u32 = 0;
    let mut invalid_references_count: u32 = 0;
    let mut invalid_levels_count: u32 = 0;

    for name in &bundles {
      self.options.job.check_cancelled()?;

      let bundle: LevelBundle<'_> = LevelBundle::new(self.project, name, &self.options.job);
      let level = roster.find(name);

      let mut bundle_findings: Vec<Finding> = LevelManifestVerifier::new(&bundle).verify(level);
      let binaries: LevelBinariesOutcome = LevelBinariesVerifier::new(&bundle, game_materials.as_deref()).verify(level);

      bundle_findings.extend(binaries.findings);

      if let Some(shaders) = &binaries.shaders {
        let references: LevelReferencesOutcome =
          LevelReferencesVerifier::new(&bundle, shader_library.as_deref()).verify(shaders);

        checked_references_count += references.checked_count;
        invalid_references_count += references.invalid_count;
        bundle_findings.extend(references.findings);
      }

      // todo: Verify the detail models of `level.details`, whose entries are OGF references that `assets.ogf()` can
      // resolve. The `CDetailManager` slot grid needs research first. 25 of 94 inspected bundles have no
      // `level.details`, and an assembled tree has 22 MB of detail data, so the cost is acceptable.

      // todo: Verify the static sounds of `level.snd_static`, resolving them as `verify_sounds` resolves references.
      // This needs a new format reader, and only 39 of 94 inspected bundles have the file.

      if !bundle_findings.is_empty() {
        invalid_levels_count += 1;
        findings.extend(bundle_findings);
      }
    }

    findings.sort_by(GamedataFindingFactory::cmp_by_asset_path_rule_and_message);

    let result: GamedataLevelsVerificationResult = GamedataLevelsVerificationResult {
      duration: started_at.elapsed(),
      findings,
      has_roster: true,
      roster_levels_count: roster.levels.len() as u32,
      checked_levels_count: bundles.len() as u32,
      invalid_levels_count,
      checked_references_count,
      invalid_references_count,
    };

    self.options.job.check_cancelled()?;

    Ok(result)
  }
}
