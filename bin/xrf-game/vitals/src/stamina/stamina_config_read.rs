use xrf_game_config::ConfigReader;

use crate::stamina::stamina_config::StaminaConfig;

impl StaminaConfig {
  /// Key of the actor section naming its condition section (`condition_sect`); the actor section itself where unset.
  pub const CONDITION_SECTION_KEY: &'static str = "condition_sect";

  /// Reads stamina from the actor's condition section. Missing or invalid keys are issues and keep Anomaly's values, as
  /// X-Ray reads each unconditioned.
  pub fn read(section: &mut ConfigReader<'_, '_>) -> Self {
    let defaults: Self = Self::default();
    let config: Self = Self {
      walk_power: section.require_or("walk_power", defaults.walk_power),
      stand_power: section.require_or("stand_power", defaults.stand_power),
      jump_power: section.require_or("jump_power", defaults.jump_power),
      run_factor: section.require_or("accel_k", defaults.run_factor),
      sprint_factor: section.require_or("sprint_k", defaults.sprint_factor),
      satiety_restore: section.require_or("satiety_power_v", defaults.satiety_restore),
      walk_weight_power: section.require_or("walk_weight_power", defaults.walk_weight_power),
      jump_weight_power: section.require_or("jump_weight_power", defaults.jump_weight_power),
      overweight_walk_factor: section.require_or("overweight_walk_k", defaults.overweight_walk_factor),
      overweight_jump_factor: section.require_or("overweight_jump_k", defaults.overweight_jump_factor),
      max_walk_weight: section.require_or("max_walk_weight", defaults.max_walk_weight),
      sprint_begin: section.require_or("cant_sprint_power_begin", defaults.sprint_begin),
      sprint_end: section.require_or("cant_sprint_power_end", defaults.sprint_end),
      walk_begin: section.require_or("cant_walk_power_begin", defaults.walk_begin),
      walk_end: section.require_or("cant_walk_power_end", defaults.walk_end),
      limp_begin: section.require_or("limping_power_begin", defaults.limp_begin),
      limp_end: section.require_or("limping_power_end", defaults.limp_end),
    };

    log::info!(
      "Stamina as [{}]: sprints under {} until over {}, jumps for {}",
      section.get_name(),
      config.sprint_begin,
      config.sprint_end,
      config.jump_power
    );

    config
  }
}
