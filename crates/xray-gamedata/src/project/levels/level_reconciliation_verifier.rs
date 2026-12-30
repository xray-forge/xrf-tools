use xrf_collections::BTreeSet;
use xrf_error::XrfResult;
use xrf_report::Finding;

use crate::project::gamedata_finding_factory::GamedataFindingFactory;
use crate::project::gamedata_project::GamedataProject;
use crate::project::gamedata_project_verify_options::GamedataProjectVerifyOptions;
use crate::project::gamedata_verification_rule::GamedataVerificationRule;
use crate::project::levels::level_bundle::LevelBundle;
use crate::project::levels::level_engine_constants::{
  LEVELS_DIRECTORY, MULTIPLAYER_MAPS_FILE, MULTIPLAYER_MAPS_SECTION, SINGLE_PLAYER_MAPS_FILE,
  SINGLE_PLAYER_MAPS_SECTION,
};
use crate::project::levels::level_roster::LevelRoster;

/// Compares the levels of the game graph, the bundles in the tree and the level map declarations.
pub(crate) struct LevelReconciliationVerifier<'a> {
  options: &'a GamedataProjectVerifyOptions,
  project: &'a GamedataProject,
}

impl<'a> LevelReconciliationVerifier<'a> {
  pub(crate) fn new(project: &'a GamedataProject, options: &'a GamedataProjectVerifyOptions) -> Self {
    Self { options, project }
  }

  /// Returns the directory names of the level bundles. A file directly under the levels root, such as `root.ltx`, is
  /// not a bundle.
  pub(crate) fn bundle_names(&self) -> XrfResult<BTreeSet<String>> {
    self.options.job.check_cancelled()?;

    // A listing of the levels root tells its directories from its files.
    self.options.job.check_cancelled()?;

    Ok(
      self
        .project
        .search()
        .list_children(LEVELS_DIRECTORY)?
        .directories
        .into_iter()
        .collect(),
    )
  }

  pub(crate) fn verify(&self, roster: &LevelRoster, bundles: &BTreeSet<String>) -> XrfResult<Vec<Finding>> {
    self.options.job.check_cancelled()?;

    let mut findings: Vec<Finding> = Vec::new();
    let declared_maps: BTreeSet<String> = self.declared_map_levels()?;

    for level in &roster.levels {
      self.options.job.check_cancelled()?;

      if !bundles.contains(&level.name) {
        findings.push(GamedataFindingFactory::for_asset(
          GamedataVerificationRule::LevelsMissingBundle,
          LevelBundle::path_of(&level.name),
          format!(
            "Game graph declares level [{}] with id {}, but no level bundle exists for it",
            level.name, level.id
          ),
        ));
      }

      if !declared_maps.contains(&level.name) {
        findings.push(GamedataFindingFactory::for_asset(
          GamedataVerificationRule::LevelsUndeclaredMap,
          LevelBundle::path_of(&level.name),
          format!(
            "Game graph declares level [{}], but no level map is declared for it in [{SINGLE_PLAYER_MAPS_SECTION}] or [{MULTIPLAYER_MAPS_SECTION}]",
            level.name
          ),
        ));
      }
    }

    let roster_names: BTreeSet<&str> = roster.names();

    for bundle in bundles {
      self.options.job.check_cancelled()?;

      if !roster_names.contains(bundle.as_str()) {
        findings.push(GamedataFindingFactory::for_asset(
          GamedataVerificationRule::LevelsOrphanBundle,
          LevelBundle::path_of(bundle),
          format!("Level bundle [{bundle}] is not reachable from any game graph"),
        ));
      }
    }

    self.options.job.check_cancelled()?;

    Ok(findings)
  }

  /// Returns the levels that the single player and multiplayer map configurations declare.
  fn declared_map_levels(&self) -> XrfResult<BTreeSet<String>> {
    self.options.job.check_cancelled()?;

    let mut declared: BTreeSet<String> = BTreeSet::new();

    for (file, section_name) in [
      (SINGLE_PLAYER_MAPS_FILE, SINGLE_PLAYER_MAPS_SECTION),
      (MULTIPLAYER_MAPS_FILE, MULTIPLAYER_MAPS_SECTION),
    ] {
      for location in self.project.entries_with_suffix(file)? {
        self.options.job.check_cancelled()?;

        let path: &str = location.get_logical_path().as_str();

        // The LTX check reports a malformed configuration. These files are outside `configs`, but resolve in the
        // project's dialect like every other config.
        let Ok(ltx) = self
          .project
          .ltx_project
          .read_full_in_search(self.project.search(), path)
        else {
          continue;
        };

        if let Some(section) = ltx.section(section_name) {
          declared.extend(section.iter().map(|(key, _)| key.to_lowercase()));
        }
      }
    }

    self.options.job.check_cancelled()?;

    Ok(declared)
  }
}
