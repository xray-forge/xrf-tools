use serde::Serialize;
use xrf_game_contract::SoundKind;
use xrf_game_definition::Definition;

/// Factors on the strength of a sound for a creature, by the source of the sound.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
pub struct SoundFactors {
  /// Factor for a weapon fired, handled, drawn or put away.
  #[field(default = 1.0, min = 0)]
  pub weapon: f32,
  /// Factor for an item used, applied together with the weapon factor to a weapon drawn or put away.
  #[field(default = 1.0, min = 0)]
  pub item: f32,
  /// Factor for the steps of a creature.
  #[field(default = 1.0, min = 0)]
  pub creature: f32,
  /// Factor for objects striking each other.
  #[field(default = 1.0, min = 0)]
  pub world: f32,
}

impl Default for SoundFactors {
  /// Creates factors of 1, which leave every sound at its own strength.
  fn default() -> Self {
    Self {
      weapon: 1.0,
      item: 1.0,
      creature: 1.0,
      world: 1.0,
    }
  }
}

impl SoundFactors {
  /// Returns the factor of a sound of `kind`.
  pub(crate) fn get(&self, kind: SoundKind) -> f32 {
    match kind {
      SoundKind::Step => self.creature,
      SoundKind::Collision => self.world,
      SoundKind::WeaponDraw | SoundKind::WeaponHolster => self.weapon * self.item,
      SoundKind::WeaponShot
      | SoundKind::WeaponStrike
      | SoundKind::WeaponEmptyClick
      | SoundKind::WeaponReload
      | SoundKind::Explosion => self.weapon,
      SoundKind::ItemUse => self.item,
    }
  }
}
