use crate::control::server::audio_gains::AudioGains;
use crate::scene::report::audio_acoustics_report::AudioAcousticsReport;
use crate::scene::report::audio_emitter_report::AudioEmitterReport;
use crate::scene::report::audio_scene_finding::AudioSceneFinding;

/// Scene playback state as of the last control tick: emitter gains and voices, unplayable sounds, targets, mixer load
/// and gains, and acoustics.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AudioSceneReport {
  pub emitters: Vec<AudioEmitterReport>,
  pub findings: Vec<AudioSceneFinding>,
  /// Emitters holding a voice, and the engine's targets for them.
  pub real_voices: u32,
  pub targets: u32,
  /// The mixer's share of the device's period, as last measured.
  pub mixer_load: f32,
  /// Master and bus gains last sent to the mixer.
  pub gains: AudioGains,
  pub acoustics: AudioAcousticsReport,
}
