use crate::host::sound::world_sound::WorldSound;
use crate::host::sound::world_sound_cue::WorldSoundCue;

/// Host cue queued for the level's sound, with its sound already read by the calling thread, so starting it reads no
/// file.
pub(crate) struct QueuedCue {
  pub cue: WorldSoundCue,
  pub sound: WorldSound,
}
