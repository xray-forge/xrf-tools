use xrf_game_ballistics::BallisticsConfig;
use xrf_game_config::{ConfigIssues, ConfigSource};
use xrf_game_death::{BodyReleaseConfig, DeathLootConfig};
use xrf_game_health::RankImmunity;
use xrf_game_sound::MaterialSoundsConfig;

/// Reader of the rule crates' configs for a new game: finds each section or file, and uses the crate's defaults, with
/// an issue, when it is missing.
pub(crate) struct GameStartConfigs;

impl GameStartConfigs {
  /// Reads the death loot rules from `managers\drop_manager.ltx`, adding an issue for each mistyped line.
  ///
  /// Without the file, dead stalkers keep their inventory and drop nothing.
  pub(crate) fn read_death_loot(configs: &dyn ConfigSource, issues: &mut ConfigIssues) -> DeathLootConfig {
    match configs.read_file(DeathLootConfig::FILE) {
      Ok(file) => DeathLootConfig::read(&file, issues),
      Err(error) => {
        issues.push_file(
          DeathLootConfig::FILE,
          format!("does not read, so the dead keep what they held and drop nothing: {error}"),
        );

        DeathLootConfig::default()
      }
    }
  }

  /// Reads the body release rules from `managers\release_body_manager.ltx`, adding an issue for each mistyped key.
  ///
  /// Without the file, xrf-engine's defaults apply.
  pub(crate) fn read_body_release(configs: &dyn ConfigSource, issues: &mut ConfigIssues) -> BodyReleaseConfig {
    match configs.read_file(BodyReleaseConfig::FILE) {
      Ok(file) => BodyReleaseConfig::read(&file, issues),
      Err(error) => {
        issues.push_file(
          BodyReleaseConfig::FILE,
          format!("does not read, so corpses go by xrf-engine's defaults: {error}"),
        );

        BodyReleaseConfig::default()
      }
    }
  }

  /// Reads the collide sound volumes from `[sound]` in `system.ltx`; a value that does not read keeps its default and
  /// adds an issue.
  pub(crate) fn read_material_sounds(configs: &dyn ConfigSource, issues: &mut ConfigIssues) -> MaterialSoundsConfig {
    configs
      .get_system()
      .require_section(MaterialSoundsConfig::SECTION, issues)
      .map_or_else(MaterialSoundsConfig::default, |mut section| {
        MaterialSoundsConfig::read(&mut section)
      })
  }

  /// Reads the bullet settings from `[bullet_manager]`; a value that does not read keeps its default and adds an issue.
  pub(crate) fn read_ballistics(configs: &dyn ConfigSource, issues: &mut ConfigIssues) -> BallisticsConfig {
    configs
      .get_system()
      .require_section(BallisticsConfig::SECTION, issues)
      .map_or_else(BallisticsConfig::default, |mut section| {
        BallisticsConfig::read(&mut section)
      })
  }

  /// Reads the hit factors of stalker ranks from `[ranks_properties]`; without the section, every rank takes full hits.
  pub(crate) fn read_ranks(configs: &dyn ConfigSource, issues: &mut ConfigIssues) -> RankImmunity {
    configs
      .get_system()
      .require_section(RankImmunity::SECTION, issues)
      .map_or_else(RankImmunity::default, |mut section| RankImmunity::read(&mut section))
  }
}
