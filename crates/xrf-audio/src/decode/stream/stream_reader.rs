use std::sync::Arc;

use xrf_collections::rtrb::Consumer;

use crate::decode::sound_channels::SoundChannels;
use crate::decode::stream::stream_control::StreamControl;
use crate::decode::stream::stream_shared::StreamShared;
use crate::voice::cursor::stereo_frame::StereoFrame;

/// Audio thread's end of a stream, which takes decoded frames in the sound's own channels without a lock.
///
/// Dropping it stops the decoder thread. It must be dropped off the audio thread, so the mixer hands it back.
#[derive(Debug)]
pub struct StreamReader {
  samples: Consumer<f32>,
  shared: Arc<StreamShared>,
  start_frame: u64,
}

impl StreamReader {
  pub(crate) fn new(samples: Consumer<f32>, shared: Arc<StreamShared>, start_frame: u64) -> Self {
    Self {
      samples,
      shared,
      start_frame,
    }
  }

  /// Returns a handle for the control side to loop the stream or read why it failed.
  pub fn get_control(&self) -> StreamControl {
    StreamControl::new(Arc::clone(&self.shared))
  }

  pub(crate) fn get_sample_rate(&self) -> u32 {
    self.shared.format.sample_rate
  }

  pub(crate) fn get_frames_count(&self) -> u64 {
    self.shared.format.frames_count
  }

  /// Returns the source frame the stream started at.
  pub(crate) fn get_start_frame(&self) -> u64 {
    self.start_frame
  }

  pub(crate) fn get_channels(&self) -> SoundChannels {
    self.shared.format.channels
  }

  /// Takes the next frame, or returns `None` when it is not decoded yet or the stream ended.
  pub(crate) fn pop_frame(&mut self) -> Option<StereoFrame> {
    if self.samples.slots() < self.get_channels().get_count() {
      return None;
    }

    let left: f32 = self.samples.pop().ok()?;
    let right: f32 = match self.get_channels() {
      SoundChannels::Mono => left,
      SoundChannels::Stereo => self.samples.pop().ok()?,
    };

    Some(StereoFrame { left, right })
  }

  /// Returns whether no frame will follow: decoding ended and every frame was taken.
  pub(crate) fn is_drained(&self) -> bool {
    self.shared.is_ended() && self.samples.slots() < self.get_channels().get_count()
  }
}
