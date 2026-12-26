use std::time::Duration;

use xrf_audio_scene::AudioSceneEmitter;

use crate::contract::sound::world_sound_kind::WorldSoundKind;

/// Sound a scene plays, as the world schedules it; the clock alone decides whether it still plays, never the audio.
#[derive(Clone, Debug)]
pub(crate) struct LiveEmitter {
  pub(crate) emitter: AudioSceneEmitter,
  pub(crate) kind: WorldSoundKind,
  /// Helper id of the level object it plays at, if any.
  pub(crate) object: Option<u32>,
  /// End of the play in the sound's time; `None` while looped.
  pub(crate) end: Option<Duration>,
  /// Whether no frame has carried it yet, so that a short sound is sent even once it is over.
  pub(crate) is_new: bool,
}
