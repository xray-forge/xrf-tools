use std::sync::Arc;
use std::time::Duration;

use crate::audio_bus::AudioBus;

/// One sound scheduled by a scene's host, like the engine's emitter. The scene's clock gives the position in the sound.
#[derive(Clone, Debug, PartialEq)]
pub struct AudioSceneEmitter {
  /// Id of one play of the sound; a new play takes a new id.
  pub id: u64,
  /// Reference of the sound, read through the scene's asset source.
  pub sound: Arc<str>,
  pub bus: AudioBus,
  /// Position in the scene's space, or relative to the listener for a 2D sound.
  pub position: [f32; 3],
  /// Velocity in metres a second, zero for a still sound, which shifts the pitch. Across a jump it is the speed along
  /// the path, never the leap itself.
  pub velocity: [f32; 3],
  /// Start of the sound on the scene's clock.
  pub start: Duration,
  /// Offset into the sound at which it starts, at the sound's own speed.
  pub offset: Duration,
  /// Start of a deferred stop on the scene's clock.
  pub stop: Option<Duration>,
  pub is_looped: bool,
  pub is_2d: bool,
  /// Volume, the engine's `p_source.volume`.
  pub volume: f32,
  /// Playback speed, the engine's `p_source.freq`.
  pub frequency: f32,
  pub min_distance: f32,
  pub max_distance: f32,
  pub base_volume: f32,
  /// Whether the scene's walls muffle the sound.
  pub is_occluded: bool,
  /// Whether the sound feeds the listener's reverb.
  pub has_reverb: bool,
}
