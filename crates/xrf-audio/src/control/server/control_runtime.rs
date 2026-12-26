use std::time::Duration;

use crate::acoustics::scene::simulation_pace::SimulationPace;
use crate::scene::render::bank::sound_bank::SoundBank;
use crate::scene::render::stream_launcher::StreamLauncher;

/// Threading and timing of a control side: its sound bank, stream launcher, tick and acoustics pace.
pub(crate) struct ControlRuntime {
  pub(crate) bank: SoundBank,
  pub(crate) streams: StreamLauncher,
  /// Longest time between two ticks.
  pub(crate) tick: Duration,
  pub(crate) pace: SimulationPace,
}

impl ControlRuntime {
  /// Creates the runtime of the control thread: sounds are read on another thread, each stream decodes on its own, and
  /// the acoustics run in real time.
  pub(crate) fn threaded(tick: Duration) -> Self {
    Self {
      bank: SoundBank::threaded(),
      streams: StreamLauncher::Threads,
      tick,
      pace: SimulationPace::RealTime,
    }
  }
}
