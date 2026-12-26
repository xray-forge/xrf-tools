use std::sync::Arc;

use xrf_collections::rtrb::Producer;

use crate::mixer::tap::audio_tap_block::AudioTapBlock;
use crate::mixer::tap::tap_shared::TapShared;

/// Audio thread's end of a tap, which pushes each block of the mix into its ring, or counts it as dropped when the ring
/// is full, without allocating.
///
/// The control side creates it with its reader ([`crate::AudioTap`]), and gets it back to free once the reader is
/// dropped or another tap replaces it.
#[derive(Debug)]
pub(crate) struct MixerTap {
  blocks: Producer<AudioTapBlock>,
  shared: Arc<TapShared>,
}

impl MixerTap {
  pub(crate) fn new(blocks: Producer<AudioTapBlock>, shared: Arc<TapShared>) -> Self {
    Self { blocks, shared }
  }

  /// Takes the mix from the next block on, at `rate` frames a second.
  pub(crate) fn start(&self, rate: u32) {
    self.shared.set_rate(rate);
  }

  /// Pushes the stereo pairs of the block starting at mixer frame `frame`, while the stream runs.
  pub(crate) fn push(&mut self, frame: u64, samples: &[f32]) {
    if self.shared.get_end().is_some() {
      return;
    }

    let mut block: AudioTapBlock = AudioTapBlock {
      frame,
      samples: [0.0; AudioTapBlock::SAMPLES],
    };

    block.samples.copy_from_slice(samples);

    if self.blocks.push(block).is_err() {
      self.shared.add_dropped();
    }
  }

  /// Ends the stream when `rate` differs from the tap's.
  pub(crate) fn follow_rate(&self, rate: u32) {
    if rate != self.shared.get_rate() {
      self.shared.end_at_rate(rate);
    }
  }

  /// Returns whether the reader was dropped.
  pub(crate) fn is_abandoned(&self) -> bool {
    self.blocks.is_abandoned()
  }
}
