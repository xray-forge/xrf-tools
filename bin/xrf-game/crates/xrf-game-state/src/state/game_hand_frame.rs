use xrf_game_weapons::WeaponHand;

/// Player's drawn firearm in a frame: its state and motion for the first-person hands, and its dispersion for the
/// crosshair. The rounds are in the subscribed `GameWeaponModel`.
#[derive(Clone, Debug, PartialEq)]
pub struct GameHandFrame {
  pub hand: WeaponHand,
  /// Microseconds of loop time stepped by the weapons system, the clock of the motion's start and end.
  pub now: u64,
  /// Dispersion of the player's shots in radians, which opens the crosshair.
  pub dispersion: f32,
}
