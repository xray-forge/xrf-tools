use xrf_game_movement::WalkMode;

/// Player settings from the tree's configs, read as a new game starts: walking (`[actor]`) and own step volume
/// (`[hud_sound]`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GamePlayerConfig {
  pub walk: WalkMode,
  /// First-person step volume factor (`[hud_sound] hud_step_sound_vol_k`).
  pub step_volume: f32,
}
