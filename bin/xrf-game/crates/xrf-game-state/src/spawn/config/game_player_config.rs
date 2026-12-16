use xrf_game_config::{ConfigIssues, ConfigSource};
use xrf_game_movement::WalkMode;
use xrf_game_vitals::{MetabolismConfig, StaminaConfig};

/// Player settings from the tree's configs, read as a new game starts: walking (`[actor]`), stamina and metabolism
/// (the section its `condition_sect` names).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GamePlayerConfig {
  pub(crate) walk: WalkMode,
  pub(crate) stamina: StaminaConfig,
  pub(crate) metabolism: MetabolismConfig,
}

impl GamePlayerConfig {
  /// Reads player settings from `system.ltx`: walking from `[actor]`, stamina and metabolism from the section its
  /// `condition_sect` names (`[actor]` itself where unset, as `LoadCondition` reads it).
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
