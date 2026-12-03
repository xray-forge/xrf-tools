use xrf_game_movement::WalkMode;
use xrf_game_vitals::StaminaConfig;

use crate::view::camera_effects::game_head_bob_config::GameHeadBobConfig;

/// Player settings from the tree's configs, read as a new game starts: walking (`[actor]`), stamina (the section its
/// `condition_sect` names), own step volume (`[hud_sound]`) and the head bob (`[bobbing_effector]`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GamePlayerConfig {
  pub walk: WalkMode,
  pub stamina: StaminaConfig,
  /// First-person step volume factor (`[hud_sound] hud_step_sound_vol_k`).
  pub step_volume: f32,
  pub head_bob: GameHeadBobConfig,
}
