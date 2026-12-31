use xrf_world::WorldEffectKey;

/// Part of the game that gives the world lights, effects or sounds by key, so that no two parts share a key.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum GameEffectGroup {
  /// Shots of the player's weapon.
  Shot,
  Explosion,
  /// Projectiles over their whole flight.
  Flight,
  /// Projectiles while their engine burns.
  Engine,
}

impl GameEffectGroup {
  /// Returns the key of what is the `index`th of its sort that `id` gives.
  pub(crate) fn get_key(self, id: u64, index: u32) -> WorldEffectKey {
    WorldEffectKey {
      group: self as u32,
      id,
      index,
    }
  }
}
