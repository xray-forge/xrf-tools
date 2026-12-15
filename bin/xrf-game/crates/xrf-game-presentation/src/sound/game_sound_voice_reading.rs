use serde::Serialize;
use xrf_world::{WorldSoundCategory, WorldSoundKind, WorldSoundVoiceReport};

/// One sound a scene plays as agents read it, its place and distance named with their units, as
/// [`WorldSoundVoiceReport`] keeps them; gains and shares are linear ratios.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameSoundVoiceReading<'a> {
  /// The emitter's id, stable while the same play goes on.
  pub(crate) id: u64,
  /// The sound's reference.
  pub(crate) sound: &'a str,
  pub(crate) kind: WorldSoundKind,
  pub(crate) category: WorldSoundCategory,
  /// The level object it plays for, by the id its helper carries; null for a sound of no object.
  pub(crate) object_id: Option<u32>,
  /// Engine space metres; from the listener for a 2D sound.
  pub(crate) position_m: [f32; 3],
  pub(crate) is_2d: bool,
  /// Metres from the listener; null for a 2D sound.
  pub(crate) distance_m: Option<f32>,
  /// Linear gain after its volume, fade and distance, before walls; null until the audio has taken it.
  pub(crate) gain: Option<f32>,
  /// The share of it heard unobstructed by the level's walls, from 0 to 1; null until the audio has taken it.
  pub(crate) occlusion: Option<f32>,
  /// What the walls in its way let through in each band (below 800 Hz, to 8 kHz, above), from 0 to 1.
  pub(crate) transmission: Option<[f32; 3]>,
  /// How much of it the listener's reverb hears, a ratio.
  pub(crate) reverb_send: Option<f32>,
  /// Whether it reaches the ears through the HRTF rather than panned.
  pub(crate) is_binaural: bool,
  /// Whether it holds one of the engine's targets, so plays on the device.
  pub(crate) is_real: bool,
  /// Whether its sound is still being read.
  pub(crate) is_loading: bool,
  /// Times the audio started its voice over, having starved or ended early.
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
