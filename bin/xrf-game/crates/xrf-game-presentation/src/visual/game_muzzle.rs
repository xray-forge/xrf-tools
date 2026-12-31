use xrf_world::WorldHostEffect;

use crate::visual::game_fading_light::GameFadingLight;

/// Effects of the player's shots at the muzzle, kept by presentation until the world takes them.
///
/// It holds the last flash, the started effects, the shots that push the grass, and the random state that varies
/// flashes.
#[derive(Debug)]
pub(crate) struct GameMuzzle {
  pub(crate) light: Option<GameFadingLight>,
  pub(crate) started: Vec<WorldHostEffect>,
  /// Key of the fired weapon, once per shot.
  pub(crate) grass_shots: Vec<u64>,
  random: u32,
}

impl GameMuzzle {
  /// Start of the random sequence, any odd number.
  const SEED: u32 = 0x9E37_79B9;

  pub(crate) fn new() -> Self {
    Self {
      light: None,
      started: Vec::new(),
      grass_shots: Vec::new(),
      random: Self::SEED,
    }
  }

  /// Returns `base` varied by up to `spread` either way, as `Random.randFs(spread, base)`, from a xorshift generator.
  pub(crate) fn vary(&mut self, spread: f32, base: f32) -> f32 {
    self.random ^= self.random << 13;
    self.random ^= self.random >> 17;
    self.random ^= self.random << 5;

    let unit: f32 = (self.random >> 8) as f32 / (1u32 << 24) as f32;

    base + spread * (unit * 2.0 - 1.0)
  }
}
