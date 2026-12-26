use std::sync::atomic::{AtomicU32, Ordering};

/// Decay time of the listener's reverb in each band, in seconds, or zero for no reverb.
///
/// The control side writes it from the heard scene's simulation, and the mixer reads it once a block.
#[derive(Debug, Default)]
pub(crate) struct ReverbParameters {
  times: [AtomicU32; 3],
}

impl ReverbParameters {
  pub(crate) fn get_times(&self) -> [f32; 3] {
    self
      .times
      .each_ref()
      .map(|time| f32::from_bits(time.load(Ordering::Relaxed)))
  }

  /// Sets the decay time of each band; a negative or non-finite one means no reverb in that band.
  pub(crate) fn set_times(&self, times: [f32; 3]) {
    for (slot, time) in self.times.iter().zip(times) {
      let time: f32 = if time.is_finite() { time.max(0.0) } else { 0.0 };

      slot.store(time.to_bits(), Ordering::Relaxed);
    }
  }
}
