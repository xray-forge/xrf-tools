use xrf_game_serialization::StateSerialize;

/// Weapon row (`CSE_ALifeItemWeapon`): the magazine, which holds one ammo type at a time, kept offline too. What is
/// fitted to the weapon are objects of their own, which it holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, StateSerialize)]
pub struct ObjectWeapon {
  /// Rounds in the magazine (`a_elapsed`).
  pub rounds: u16,
  /// Index of the loaded ammo in the weapon's `ammo_class` list (`ammo_type`).
  pub ammo_type: u8,
}

impl ObjectWeapon {
  /// A new weapon: an empty magazine for the first ammo type.
  pub const NEW: Self = Self {
    rounds: 0,
    ammo_type: 0,
  };
}
