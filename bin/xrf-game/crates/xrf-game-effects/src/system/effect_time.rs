use xrf_game_loop::LoopTime;

/// One moment on both clocks that effects run on.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EffectTime {
  /// The loop's tick and tick length.
  pub simulation: LoopTime,
  /// Game milliseconds since the start.
  pub game: u64,
}
