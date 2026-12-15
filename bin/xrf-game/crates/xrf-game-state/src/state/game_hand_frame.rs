use xrf_game_weapons::WeaponHand;

/// The firearm the player has drawn as a frame shows it: what it is doing and the motion it plays, for the hands drawn
/// in first person, and how far its shots disperse, for the crosshair. Its rounds are the subscribed
/// `GameWeaponModel`'s.
#[derive(Clone, Debug, PartialEq)]
pub struct GameHandFrame {
  pub hand: WeaponHand,
  /// Microseconds of loop time the weapons system stepped, the clock its motion's start and end are on.
  pub now: u64,
  /// Radians the player's shots disperse by, which open the crosshair.
  pub dispersion: f32,
}
