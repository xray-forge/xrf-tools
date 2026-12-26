use serde::Serialize;
use xrf_game_contract::SoundKind;
use xrf_game_definition::Definition;

/// What the strength of a sound is multiplied by to a creature, by what makes it.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
pub struct SoundFactors {
  /// For a weapon fired, handled, drawn or put away.
  #[field(default = 1.0, min = 0)]
  pub weapon: f32,
  /// For an item used, and beside the weapon's for one drawn or put away.
  #[field(default = 1.0, min = 0)]
  pub item: f32,
  /// For a creature's steps.
  #[field(default = 1.0, min = 0)]
  pub creature: f32,
  /// For things striking each other.
  #[field(default = 1.0, min = 0)]
  pub world: f32,
}

impl Default for SoundFactors {
  /// Hearing every sound as strong as it comes.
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
      SoundKind::WeaponShot | SoundKind::WeaponEmptyClick | SoundKind::WeaponReload => self.weapon,
      SoundKind::ItemUse => self.item,
    }
  }
}
