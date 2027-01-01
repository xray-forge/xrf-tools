use crate::host::sound::world_one_shot_sound::WorldOneShotSound;
use crate::host::sound::world_sound::WorldSound;

/// Request of a host's one-shot sound player to its level, taken in order on the next sound frame.
pub(crate) enum OneShotRequest {
  /// Starts a sound, already read by the calling thread so that starting it reads no file.
  Play {
    one_shot: WorldOneShotSound,
    sound: WorldSound,
  },
  /// Ends every one-shot sound played before.
  StopAll,
}
