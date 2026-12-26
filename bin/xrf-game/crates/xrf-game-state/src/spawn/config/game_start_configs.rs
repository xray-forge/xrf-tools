use xrf_game_ballistics::BallisticsConfig;
use xrf_game_config::{ConfigIssues, ConfigSource};
use xrf_game_death::{BodyReleaseConfig, DeathLootConfig};
use xrf_game_health::RankImmunity;
use xrf_game_sound::MaterialSoundsConfig;

/// Reads configs of the rule crates for a new game's start: finds the section or file each is read from in the run's
/// configs, and takes the crate's defaults where they lack it, said as an issue.
pub(crate) struct GameStartConfigs;

impl GameStartConfigs {
  /// Reads death loot's rules from `managers\drop_manager.ltx`; a tree without it keeps every dead stalker's inventory
  /// as it was and drops nothing, said as an issue in `issues`, as is each mistyped line.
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

  /// Reads body release's rules from `managers\release_body_manager.ltx`; a tree without it keeps xrf-engine's
  /// defaults, said as an issue in `issues`, as is each mistyped key.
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

  /// Reads the collide sound volumes from `system.ltx` `[sound]`, the defaults where it fails, each failure an issue.
  pub(crate) fn read_material_sounds(configs: &dyn ConfigSource, issues: &mut ConfigIssues) -> MaterialSoundsConfig {
    configs
      .get_system()
      .require_section(MaterialSoundsConfig::SECTION, issues)
      .map_or_else(MaterialSoundsConfig::default, |mut section| {
        MaterialSoundsConfig::read(&mut section)
      })
  }

  /// Reads what bullets fly by from `[bullet_manager]`, the defaults where it fails, each failure an issue.
  pub(crate) fn read_ballistics(configs: &dyn ConfigSource, issues: &mut ConfigIssues) -> BallisticsConfig {
    configs
      .get_system()
      .require_section(BallisticsConfig::SECTION, issues)
      .map_or_else(BallisticsConfig::default, |mut section| {
        BallisticsConfig::read(&mut section)
      })
  }

  /// Reads the factors stalkers take hits by for their rank from `[ranks_properties]`, every rank taking hits whole
  /// where it fails, each failure an issue.
  pub(crate) fn read_ranks(configs: &dyn ConfigSource, issues: &mut ConfigIssues) -> RankImmunity {
    configs
      .get_system()
      .require_section(RankImmunity::SECTION, issues)
      .map_or_else(RankImmunity::default, |mut section| RankImmunity::read(&mut section))
  }
}
