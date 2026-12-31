/// State of a weapon and its holder that a shot depends on, besides the attributes and the round.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShotSetup {
  /// Condition of the weapon once the shot has worn it, from 0 to 1.
  pub condition: f32,
  /// Dispersion that the holder adds, in radians.
  pub holder_dispersion: f32,
  /// Multiplier of the hit power of the holder's shots.
  pub damage_dealt: f32,
  /// Whether the holder aims down the sights.
  pub is_aiming: bool,
}
