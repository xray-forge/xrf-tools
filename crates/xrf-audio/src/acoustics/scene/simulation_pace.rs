/// Pacing of a scene's acoustics simulation.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum SimulationPace {
  /// On its own thread by the wall clock, for live playback; the control side reads the latest result.
  #[default]
  RealTime,
  /// Inline on each control tick at the same intervals on the scene's clock, so an offline render repeats exactly.
  Stepped,
}
