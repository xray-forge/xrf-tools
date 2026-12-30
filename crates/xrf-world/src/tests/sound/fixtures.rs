use std::time::Duration;

use crate::host::sound::world_sound::WorldSound;
use crate::host::sound::world_sound_info::WorldSoundInfo;

pub(crate) fn found(reference: &str, seconds: u64) -> WorldSound {
  WorldSound::new(
    reference,
    Some(WorldSoundInfo {
      length: Duration::from_secs(seconds),
      ..WorldSoundInfo::default()
    }),
  )
}

pub(crate) fn missing(reference: &str) -> WorldSound {
  WorldSound::new(reference, None)
}

pub(crate) fn seconds(seconds: u64) -> Duration {
  Duration::from_secs(seconds)
}
