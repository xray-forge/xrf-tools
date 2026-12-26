use crate::mixer::audio_mixer::AudioMixer;

/// One block of the mix after the reverb and before the master, in interleaved stereo pairs, with its first frame on
/// the mixer's clock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AudioTapBlock {
  pub frame: u64,
  pub samples: [f32; Self::SAMPLES],
}

impl AudioTapBlock {
  /// Frames in a block, as many as the mixer's.
  pub const FRAMES: usize = AudioMixer::BLOCK_FRAMES;

  /// Samples in a block, two per frame.
  pub const SAMPLES: usize = Self::FRAMES * 2;
}
