use xrf_game_objects::EntityName;

/// Player's drawn firearm as the HUD's ammo readout shows it. Its motion changes every tick and is in the frame
/// (`GameHandFrame`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameWeaponModel {
  /// Rounds in the magazine of the attack that the firearm is in, and its capacity.
  pub rounds: u16,
  pub magazine_size: u16,
  /// Entity of the loaded ammo, which a reload takes; `None` for a weapon without ammo.
  pub ammo: Option<EntityName>,
  /// Rounds of that ammo in the player's boxes.
  pub carried: u32,
  /// Shots per pull in the chosen fire mode, -1 for automatic; `None` for a weapon that no
  /// definition describes.
  pub fire_mode: Option<i8>,
}
