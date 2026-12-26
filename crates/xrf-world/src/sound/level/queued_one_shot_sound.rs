use crate::host::sound::world_one_shot_sound::WorldOneShotSound;
use crate::host::sound::world_sound::WorldSound;

/// Host one-shot sound queued for the level, already read by the calling thread so that starting it reads no file.
pub(crate) struct QueuedOneShotSound {
  pub one_shot: WorldOneShotSound,
  pub sound: WorldSound,
}
