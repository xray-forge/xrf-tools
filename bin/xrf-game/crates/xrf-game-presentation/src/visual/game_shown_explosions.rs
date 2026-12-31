use xrf_world::WorldHostEffect;

use crate::visual::game_explosion_light::GameExplosionLight;

/// Explosions that went off, as presentation keeps them: the particles the world has not taken, and the lights still
/// fading.
#[derive(Debug, Default)]
pub(crate) struct GameShownExplosions {
  pub(crate) started: Vec<WorldHostEffect>,
  pub(crate) lights: Vec<GameExplosionLight>,
  /// Count of the lights so far, which gives each its key.
  pub(crate) lit: u64,
}
