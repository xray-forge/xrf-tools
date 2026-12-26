/// State of a campfire in one frame, taken on the clock of its turns so its particles and sound follow the same turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct CampfireFrame {
  /// Whether the campfire is lit or turning on.
  pub is_lit: bool,
  /// Whether the campfire is turning.
  pub is_turning: bool,
  /// Whether the idle effect may start, and whether it may stop (`PlayIdleParticles`, `StopIdleParticles`).
  pub can_play_idle: bool,
  pub can_stop_idle: bool,
}
