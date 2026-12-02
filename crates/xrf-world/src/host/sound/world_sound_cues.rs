use std::collections::HashMap;
use std::sync::Arc;
use std::sync::mpsc::Sender;

use crate::host::sound::world_sound::WorldSound;
use crate::host::sound::world_sound_cue::WorldSoundCue;
use crate::host::world_level_source::WorldLevelSource;
use crate::sound::level::queued_cue::QueuedCue;

/// Host sound cue player for a shown level, such as for actor footsteps. Opened once from the world
/// (`World::open_sound_cues`), then played from the host's thread without waiting on render frames. Each sound is read
/// from the level source on first use on the calling thread and queued to start on the level's next sound frame. It
/// plays only into the level it was opened for; another level needs another.
pub struct WorldSoundCues {
  source: Arc<dyn WorldLevelSource>,
  /// Cue sounds by reference, each read once.
  sounds: HashMap<String, WorldSound>,
  queue: Sender<QueuedCue>,
}

impl WorldSoundCues {
  /// Creates cues for the level of `source`, queued on `queue`.
  pub(crate) fn new(source: Arc<dyn WorldLevelSource>, queue: Sender<QueuedCue>) -> Self {
    Self {
      source,
      sounds: HashMap::new(),
      queue,
    }
  }

  /// Plays `cue` on the level's next sound frame. Missing files and cues played after the level was released play
  /// nothing.
  pub fn play(&mut self, cue: WorldSoundCue) {
    let sound: WorldSound = match self.sounds.get(&cue.reference) {
      Some(sound) => sound.clone(),
      None => {
        let sound: WorldSound = self.source.read_sound(&cue.reference);

        self.sounds.insert(cue.reference.clone(), sound.clone());

        sound
      }
    };

    // The level is gone once nothing takes its cues; a sound for it has nowhere to play.
    let _ = self.queue.send(QueuedCue { cue, sound });
  }
}
