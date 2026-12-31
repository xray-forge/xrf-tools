use xrf_game_serialization::StateSerialize;

/// Throw of the weapon in hand, from its pull until its motion ends.
#[derive(Clone, Copy, Debug, Default, PartialEq, StateSerialize)]
pub struct WeaponHandThrow {
  /// Speed it would leave with now, in metres a second.
  pub speed: f32,
  /// Whether the holder holds it back.
  pub is_held: bool,
  /// Whether the weapon has left the hand, whose motion still plays to its end.
  pub has_left: bool,
}
