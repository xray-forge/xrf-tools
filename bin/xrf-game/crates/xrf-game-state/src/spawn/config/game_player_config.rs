use xrf_game_config::{ConfigIssues, ConfigSource};
use xrf_game_movement::WalkMode;
use xrf_game_vitals::{MetabolismConfig, StaminaConfig};

/// Player settings a new game starts with: walking, stamina and metabolism.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GamePlayerConfig {
  pub(crate) walk: WalkMode,
  pub(crate) stamina: StaminaConfig,
  pub(crate) metabolism: MetabolismConfig,
}

impl GamePlayerConfig {
  /// Reads walking from `[actor]` in `system.ltx`, and stamina and metabolism from the section its `condition_sect`
  /// names, or `[actor]` when unset (`LoadCondition`).
  pub(crate) fn read(configs: &dyn ConfigSource, issues: &mut ConfigIssues) -> Self {
    let (walk, condition): (WalkMode, String) = configs
      .get_system()
      .require_section(WalkMode::ACTOR_SECTION, issues)
      .map_or_else(
        || (WalkMode::default(), String::from(WalkMode::ACTOR_SECTION)),
        |mut section| {
          let condition: String = section.read_or(
            StaminaConfig::CONDITION_SECTION_KEY,
            String::from(WalkMode::ACTOR_SECTION),
          );

          (WalkMode::read(&mut section), condition)
        },
      );
    let (stamina, metabolism): (StaminaConfig, MetabolismConfig) = configs
      .get_system()
      .require_section(&condition, issues)
      .map_or_else(Default::default, |mut section| {
        (StaminaConfig::read(&mut section), MetabolismConfig::read(&mut section))
      });

    Self {
      walk,
      stamina,
      metabolism,
    }
  }
}
