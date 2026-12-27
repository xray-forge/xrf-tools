use xrf_game_serialization::StateSerialize;

/// Progress of a body's fall, in seconds.
#[derive(Clone, Copy, Debug, Default, PartialEq, StateSerialize)]
pub struct KnockdownFall {
  /// Time the body has hardly moved. It lies once this is long enough.
  pub calm: f32,
  /// Total time the body has touched anything. One that never comes to rest is laid down by this.
  pub grounded: f32,
  /// Whether the body touches nothing.
  pub is_airborne: bool,
}
