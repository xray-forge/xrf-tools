use std::time::Instant;

use crate::scene::texture::texture_cache::TextureCache;

impl TextureCache {
  /// Copies each sequence's frame at `now`, on the frame clock, into its slot's texture if it changed. `encoder` must
  /// be submitted before the frame's draws.
  pub(crate) fn play(&mut self, encoder: &mut wgpu::CommandEncoder, now: Instant) {
    if self.sequences.is_empty() {
      return;
    }

    // Whole milliseconds, like the engine's continual clock.
    let elapsed_ms: u64 = now.saturating_duration_since(self.started).as_millis() as u64;

    for sequence in self.sequences.values_mut() {
      sequence.play(encoder, elapsed_ms);
    }
  }

  /// Returns the frame a slot's sequence shows, or `None` for a slot without one.
  #[cfg(test)]
  pub(crate) fn get_sequence_frame(&self, slot: u32) -> Option<u32> {
    self.sequences.get(&slot).map(|sequence| sequence.get_current())
  }

  /// Returns the start of the sequences' clock.
  pub(crate) fn get_sequences_start(&self) -> Instant {
    self.started
  }
}
