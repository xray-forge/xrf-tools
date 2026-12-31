use xrf_game_objects::EntityName;

/// Player's drawn weapon as the HUD's ammo readout shows it. Its motion changes every tick and is in the frame
/// (`GameHandFrame`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameWeaponModel {
  /// Rounds in the magazine of the attack that the weapon is in, and its capacity, which is 0 for one that is thrown.
  pub rounds: u16,
  pub magazine_size: u16,
  /// Entity of the loaded ammo, which a reload takes, or of the weapon itself where it is thrown; `None` for a weapon
  /// without ammo.
  pub ammo: Option<EntityName>,
  /// Rounds of that ammo in the player's boxes, or how many of the thrown weapon the player has.
  pub carried: u32,
  /// Shots per pull in the chosen fire mode, -1 for automatic; `None` for a weapon that no
  /// definition describes.
  pub fire_mode: Option<i8>,
}
