use crate::host::sound::world_one_shot_sound::WorldOneShotSound;
use crate::host::sound::world_sound::WorldSound;

/// Host one-shot sound queued for the level's sound, with its sound already read by the calling thread, so starting it reads
/// no file.
pub(crate) struct QueuedOneShotSound {
  pub one_shot: WorldOneShotSound,
  pub sound: WorldSound,
}
