use serde::Serialize;
use xrf_world::{WorldSoundCategory, WorldSoundKind, WorldSoundVoiceReport};

/// Sound a scene plays for agents, from [`WorldSoundVoiceReport`].
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameSoundVoiceReading<'a> {
  /// Id of the emitter, stable while the same sound plays.
  pub(crate) id: u64,
  /// Reference of the sound.
  pub(crate) sound: &'a str,
  pub(crate) kind: WorldSoundKind,
  pub(crate) category: WorldSoundCategory,
  /// Id of the level object it plays for, as its helper carries it; null for none.
  pub(crate) object_id: Option<u32>,
  /// Position in engine space, or relative to the listener for a 2D sound, in metres.
  pub(crate) position_m: [f32; 3],
  pub(crate) is_2d: bool,
  /// Distance from the listener in metres; null for a 2D sound.
  pub(crate) distance_m: Option<f32>,
  /// Linear gain after volume, fade and distance, before walls; null until the audio has taken it.
  pub(crate) gain: Option<f32>,
  /// Share heard past the level's walls, from 0 to 1; null until the audio has taken it.
  pub(crate) occlusion: Option<f32>,
  /// Share the walls let through in each band, from 0 to 1: below 800 Hz, to 8 kHz, above.
  pub(crate) transmission: Option<[f32; 3]>,
  /// Share of it sent to the listener's reverb.
  pub(crate) reverb_send: Option<f32>,
  /// Whether it plays through the HRTF rather than panned.
  pub(crate) is_binaural: bool,
  /// Whether it plays on the device.
  pub(crate) is_real: bool,
  /// Whether its sound is still being read.
  pub(crate) is_loading: bool,
  /// Number of times the audio restarted its voice after it starved or ended early.
  pub(crate) restarts: u32,
}

impl<'a> GameSoundVoiceReading<'a> {
  /// Creates the reading of `voice`.
  pub(crate) fn of(voice: &'a WorldSoundVoiceReport) -> Self {
    Self {
      id: voice.id,
      sound: &voice.sound,
      kind: voice.kind,
      category: voice.category,
      object_id: voice.object,
      position_m: voice.position,
      is_2d: voice.is_2d,
      distance_m: voice.distance,
      gain: voice.gain,
      occlusion: voice.occlusion,
      transmission: voice.transmission,
      reverb_send: voice.reverb_send,
      is_binaural: voice.is_binaural,
      is_real: voice.is_real,
      is_loading: voice.is_loading,
      restarts: voice.restarts,
    }
  }
}
