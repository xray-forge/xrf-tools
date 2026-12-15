/// The firearm the player has drawn as the HUD's ammo readout shows it: its magazine, the rounds carried for it and its
/// fire mode. What it does and the motion it plays move every tick and stand in the frame (`GameHandFrame`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameWeaponModel {
  /// Rounds in the magazine and how many it holds.
  pub rounds: u16,
  pub magazine_size: u16,
  /// The ammo section loaded, the one a reload takes; `None` for a weapon loading none.
  pub ammo: Option<String>,
  /// Rounds of that ammo carried in the player's boxes.
  pub carried: u32,
  /// Shots a pull fires in the fire mode chosen, -1 for automatic; `None` for a weapon of one mode.
  pub fire_mode: Option<i8>,
}
