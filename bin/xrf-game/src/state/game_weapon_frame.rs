use xrf_game_weapons::WeaponHand;

/// The firearm the player has drawn as a frame shows it: what it is doing and the motion it plays, for the hands drawn
/// in first person, and its magazine, the rounds carried for it and its fire mode, for the ammo readout.
#[derive(Clone, Debug, PartialEq)]
pub struct GameWeaponFrame {
  pub hand: WeaponHand,
  /// Microseconds of loop time the weapons system stepped, the clock its motion's start and end are on.
  pub now: u64,
  /// Rounds in the magazine and how many it holds.
  pub rounds: u16,
  pub magazine_size: u16,
  /// The ammo section loaded, the one a reload takes; `None` for a weapon loading none.
  pub ammo: Option<String>,
  /// Rounds of that ammo carried in the player's boxes.
  pub carried: u32,
  /// Shots a pull fires in the fire mode chosen, -1 for automatic; `None` for a weapon of one mode.
  pub fire_mode: Option<i8>,
  /// Radians the player's shots disperse by, which open the crosshair.
  pub dispersion: f32,
  /// Radians the weapon's recoil climbed and swung the view, zero with none playing.
  pub recoil: (f32, f32),
}
