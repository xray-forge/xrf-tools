use std::time::Duration;

use crate::decode::sound_channels::SoundChannels;

/// Format of a sound's audio track from its header, enough to play the sound before decoding any frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SoundFormat {
  pub sample_rate: u32,
  pub channels: SoundChannels,
  /// Number of frames in each channel.
  pub frames_count: u64,
}

impl SoundFormat {
  pub fn get_duration(&self) -> Duration {
    self.to_duration(self.frames_count)
  }

  /// Returns the playing time of `frame` frames at the sound's own rate.
  pub fn to_duration(self, frame: u64) -> Duration {
    Duration::from_secs_f64(frame as f64 / f64::from(self.sample_rate.max(1)))
  }

  /// Returns the frame at `position`, clamped to the sound.
  pub fn to_frame(self, position: Duration) -> u64 {
    ((position.as_secs_f64() * f64::from(self.sample_rate)) as u64).min(self.frames_count)
  }
}
