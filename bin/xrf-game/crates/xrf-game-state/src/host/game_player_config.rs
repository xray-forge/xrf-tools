use xrf_game_movement::WalkMode;
use xrf_game_vitals::{MetabolismConfig, StaminaConfig};

/// Player settings from the tree's configs, read as a new game starts: walking (`[actor]`), stamina and metabolism
/// (the section its `condition_sect` names).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GamePlayerConfig {
  pub walk: WalkMode,
  pub stamina: StaminaConfig,
  pub metabolism: MetabolismConfig,
}
