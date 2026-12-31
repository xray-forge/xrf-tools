/// Pacing of a scene's simulated reverb.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum SimulationPace {
  /// On its own thread by the wall clock, for live playback; the control side reads the latest one.
  #[default]
  RealTime,
  /// Inline on the control ticks at the same interval on the scene's clock, so an offline render repeats exactly.
  Stepped,
}
