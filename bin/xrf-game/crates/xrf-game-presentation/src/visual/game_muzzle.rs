use xrf_world::WorldHostEffect;

use crate::visual::game_shot_light::GameShotLight;

/// What the player's shots leave at the muzzle as presentation alone: the last shot's flash, the effects started since
/// the world last took them, the weapons whose shots since then push the grass, and the run of numbers flashes are
/// varied by.
#[derive(Debug)]
pub(crate) struct GameMuzzle {
  pub(crate) light: Option<GameShotLight>,
  pub(crate) started: Vec<WorldHostEffect>,
  /// The keys of the weapons fired, one a shot.
  pub(crate) grass_shots: Vec<u64>,
  random: u32,
}

impl GameMuzzle {
  /// Where the run of numbers starts, any odd word.
  const SEED: u32 = 0x9E37_79B9;

  pub(crate) fn new() -> Self {
    Self {
      light: None,
      started: Vec::new(),
      grass_shots: Vec::new(),
      random: Self::SEED,
    }
  }

  /// `Random.randFs(spread, base)`: `base` strayed by up to `spread` either way, by xorshift.
  pub(crate) fn vary(&mut self, (spread, base): (f32, f32)) -> f32 {
    self.random ^= self.random << 13;
    self.random ^= self.random >> 17;
    self.random ^= self.random << 5;

    let unit: f32 = (self.random >> 8) as f32 / (1u32 << 24) as f32;

    base + spread * (unit * 2.0 - 1.0)
  }
}
