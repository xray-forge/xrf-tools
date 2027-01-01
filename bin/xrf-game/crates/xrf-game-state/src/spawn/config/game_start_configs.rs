use xrf_game_ballistics::BallisticsConfig;
use xrf_game_config::{ConfigIssues, ConfigSource};
use xrf_game_death::{BodyReleaseConfig, DeathLootConfig, LootCountsDefinitions};
use xrf_game_health::RankImmunity;
use xrf_game_sound::MaterialSoundsConfig;

use crate::spawn::config::game_alife_config::GameAlifeConfig;
use crate::spawn::config::game_player_config::GamePlayerConfig;

/// Settings of the rule crates that a new game reads from its configs. A missing section or file gives the defaults of
/// its crate, with an issue.
#[derive(Clone, Debug)]
pub(crate) struct GameStartConfigs {
  /// A-Life and the day clock, from `[alife]`.
  pub(crate) alife: GameAlifeConfig,
  pub(crate) player: GamePlayerConfig,
  /// Collide sound volumes, from `[sound]`.
  pub(crate) material_sounds: MaterialSoundsConfig,
  /// Bullets, from `[bullet_manager]`.
  pub(crate) ballistics: BallisticsConfig,
  /// Hit factors of stalker ranks, from `[ranks_properties]`.
  pub(crate) ranks: RankImmunity,
  /// Death loot, from `managers\drop_manager.ltx`.
  pub(crate) death_loot: DeathLootConfig,
  /// Release of bodies, from `managers\release_body_manager.ltx`.
  pub(crate) body_release: BodyReleaseConfig,
}

impl GameStartConfigs {
  /// Reads the settings of a new game whose player has the config section `actor`, adding an issue for each that does
  /// not read.
  pub(crate) fn read(configs: &dyn ConfigSource, actor: &str, issues: &mut ConfigIssues) -> Self {
    Self {
      alife: GameAlifeConfig::read(configs, issues),
      player: GamePlayerConfig::read(configs, actor, issues),
      material_sounds: Self::read_material_sounds(configs, issues),
      ballistics: Self::read_ballistics(configs, issues),
      ranks: Self::read_ranks(configs, issues),
      death_loot: Self::read_death_loot(configs, issues),
      body_release: Self::read_body_release(configs, issues),
    }
  }

  /// Adds an issue when the death loot names drops that no table of `counts` counts for every dead creature.
  pub(crate) fn check_loot_counts(&self, counts: &LootCountsDefinitions, issues: &mut ConfigIssues) {
    if self.death_loot.count_sections() > 0 && !counts.has_default() {
      issues.push_file(
        DeathLootConfig::FILE,
        "names drops, but nothing declares [loot_counts.default], so the dead drop only what another table counts",
      );
    }
  }

  /// Logs the settings of A-Life, of death loot with the number of its `counts`, and of the release of bodies.
  pub(crate) fn log(&self, counts: &LootCountsDefinitions) {
    let GameAlifeConfig { settings, clock } = &self.alife;

    log::info!(
      "Death loot: {} items kept, {} sections of drops or multipliers, {} tables of counts",
      self.death_loot.count_kept(),
      self.death_loot.count_sections(),
      counts.count()
    );
    log::info!(
      "Body release: past {} corpses, those lain {:?} beyond {} m of the player go",
      self.body_release.max_bodies,
      self.body_release.idle_after_death,
      self.body_release.min_distance
    );
    log::info!(
      "A-Life switches objects online within {} m and offline beyond {} m, every {:?}; the day starts at {:.0} s \
       past midnight, {} game seconds a second",
      settings.get_online_distance(),
      settings.get_offline_distance(),
      settings.get_update_interval(),
      clock.start_time,
      clock.factor
    );
  }

  /// Reads the death loot rules from `managers\drop_manager.ltx`, adding an issue for each mistyped line.
  ///
  /// Without the file, dead stalkers keep their inventory and drop nothing.
  fn read_death_loot(configs: &dyn ConfigSource, issues: &mut ConfigIssues) -> DeathLootConfig {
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
  fn read_body_release(configs: &dyn ConfigSource, issues: &mut ConfigIssues) -> BodyReleaseConfig {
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
  fn read_material_sounds(configs: &dyn ConfigSource, issues: &mut ConfigIssues) -> MaterialSoundsConfig {
    configs
      .get_system()
      .require_section(MaterialSoundsConfig::SECTION, issues)
      .map_or_else(MaterialSoundsConfig::default, |mut section| {
        MaterialSoundsConfig::read(&mut section)
      })
  }

  /// Reads the bullet settings from `[bullet_manager]`; a value that does not read keeps its default and adds an issue.
  fn read_ballistics(configs: &dyn ConfigSource, issues: &mut ConfigIssues) -> BallisticsConfig {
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
