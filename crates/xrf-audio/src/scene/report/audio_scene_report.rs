use xrf_audio_scene::AudioGains;

use crate::scene::report::audio_acoustics_report::AudioAcousticsReport;
use crate::scene::report::audio_emitter_report::AudioEmitterReport;
use crate::scene::report::audio_scene_finding::AudioSceneFinding;

/// Scene playback state as of the last control tick: emitter gains and voices, unplayable sounds, targets, mixer load
/// and gains, and acoustics.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AudioSceneReport {
  pub emitters: Vec<AudioEmitterReport>,
  pub findings: Vec<AudioSceneFinding>,
  /// Number of emitters that hold a voice.
  pub real_voices: u32,
  pub targets: u32,
  /// Render time of the mixer's last buffer divided by its playing time.
  pub mixer_load: f32,
  /// Master and bus gains last sent to the mixer.
  pub gains: AudioGains,
  pub acoustics: AudioAcousticsReport,
}
