use xrf_audio_scene::AudioBus;

use crate::voice::voice_source::VoiceSource;

/// Voice to start.
#[derive(Debug)]
pub struct AudioPlay {
  pub source: VoiceSource,
  pub bus: AudioBus,
  /// Linear gain, 1 for the recorded level. A negative or non-finite gain is silence.
  pub gain: f32,
  /// Playback speed, 1 for the sound's own rate; the engines' `frequency`. A value that is not above zero plays at 1.
  pub rate: f32,
  /// Linear gains of the left and right outputs, both 1 for the sound as recorded.
  pub pan: [f32; 2],
  /// Frame of the mixer's clock ([`crate::AudioMixerMeter::get_frames`]) at which the source's first frame plays.
  ///
  /// A frame still ahead is waited for in silence; one already passed starts that far into the source. `None` starts
  /// with the block in which the mixer takes the voice.
  pub at: Option<u64>,
}

impl AudioPlay {
  /// Creates a voice at the sound's own volume and speed, not spatialized, that starts with the next block.
  pub fn new(source: VoiceSource, bus: AudioBus) -> Self {
    Self {
      source,
      bus,
      gain: 1.0,
      rate: 1.0,
      pan: [1.0, 1.0],
      at: None,
    }
  }
}
