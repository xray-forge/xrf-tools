/// How a campfire stands this frame, told by the clock its turns run on, so its particles and its sound follow one
/// turn whatever clock they play by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct CampfireFrame {
  /// Whether it is lit, or turning to be.
  pub is_lit: bool,
  /// Whether a turn is under way.
  pub is_turning: bool,
  /// Whether its idle may start, and whether it may stop (`PlayIdleParticles`, `StopIdleParticles`).
  pub can_play_idle: bool,
  pub can_stop_idle: bool,
}
