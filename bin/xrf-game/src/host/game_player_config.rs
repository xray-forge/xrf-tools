use xrf_game_movement::WalkMode;
use xrf_game_vitals::{MetabolismConfig, StaminaConfig};

use crate::hud::game_crosshair_config::GameCrosshairConfig;
use crate::view::camera_effects::game_head_bob_config::GameHeadBobConfig;

/// Player settings from the tree's configs, read as a new game starts: walking (`[actor]`), stamina and metabolism
/// (the section its `condition_sect` names), own step and weapon volumes (`[hud_sound]`), the head bob
/// (`[bobbing_effector]`) and the crosshair (`[hud_cursor]`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GamePlayerConfig {
  pub walk: WalkMode,
  pub stamina: StaminaConfig,
  pub metabolism: MetabolismConfig,
  /// First-person step volume factor (`[hud_sound] hud_step_sound_vol_k`).
  pub step_volume: f32,
  /// First-person weapon volume factor (`[hud_sound] hud_sound_vol_k`).
  pub hud_volume: f32,
  pub head_bob: GameHeadBobConfig,
  pub crosshair: GameCrosshairConfig,
}
