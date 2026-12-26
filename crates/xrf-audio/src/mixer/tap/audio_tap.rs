use std::sync::Arc;
use std::time::Duration;

use xrf_collections::rtrb::{Consumer, RingBuffer};

use crate::mixer::tap::audio_tap_block::AudioTapBlock;
use crate::mixer::tap::audio_tap_end::AudioTapEnd;
use crate::mixer::tap::mixer_tap::MixerTap;
use crate::mixer::tap::tap_shared::TapShared;

/// Reader of the mix after the reverb and before the master, so without the editor's volume, through a ring of the
/// requested length.
///
/// A block that does not fit the ring is dropped and counted, leaving a gap in the frames. Dropping the tap removes it
/// from the mixer at its next block.
pub struct AudioTap {
  blocks: Consumer<AudioTapBlock>,
  shared: Arc<TapShared>,
}

impl AudioTap {
  /// Creates a tap that holds `length` of the mix at `rate`, and the end the mixer pushes into.
  pub(crate) fn new(length: Duration, rate: u32) -> (Self, MixerTap) {
    let frames: usize = (length.as_secs_f64() * f64::from(rate.max(1))).round() as usize;
    let capacity: usize = frames.div_ceil(AudioTapBlock::FRAMES).max(1);
    let (producer, blocks) = RingBuffer::new(capacity);
    let shared: Arc<TapShared> = Arc::default();

    shared.set_rate(rate);

    (
      Self {
        blocks,
        shared: Arc::clone(&shared),
      },
      MixerTap::new(producer, shared),
    )
  }

  /// Returns the next block of the mix, or `None` when none is ready.
  ///
  /// # Errors
  ///
  /// Returns why the stream ended, once every block before the end is read.
  pub fn read(&mut self) -> Result<Option<AudioTapBlock>, AudioTapEnd> {
    if let Ok(block) = self.blocks.pop() {
      return Ok(Some(block));
    }

    let Some(end) = self.shared.get_end() else {
      return Ok(None);
    };

    // The mixer may push a last block between the empty pop and the end being set. The end is set after every push, so
    // one more pop finds that block.
    match self.blocks.pop() {
      Ok(block) => Ok(Some(block)),
      Err(_) => Err(end),
    }
  }

  /// Returns the rate of the tap's blocks, in frames a second.
  pub fn get_rate(&self) -> u32 {
    self.shared.get_rate()
  }

  /// Returns the number of blocks dropped because the ring was full.
  pub fn get_dropped(&self) -> u64 {
    self.shared.get_dropped()
  }
}
