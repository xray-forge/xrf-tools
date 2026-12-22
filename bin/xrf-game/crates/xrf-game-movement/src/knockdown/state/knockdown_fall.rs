use xrf_game_archive::Archived;

/// How a body's fall goes, in seconds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Archived)]
pub struct KnockdownFall {
  /// For how long it has hardly moved: long enough and it lies.
  pub calm: f32,
  /// For how long it has touched anything: one that never comes to rest is laid down.
  pub grounded: f32,
  /// Whether it touches nothing.
  pub is_airborne: bool,
}
