use std::sync::Arc;
use std::sync::mpsc::Sender;

use xrf_collections::HashMap;

use crate::host::sound::world_one_shot_sound::WorldOneShotSound;
use crate::host::sound::world_sound::WorldSound;
use crate::host::world_level_source::WorldLevelSource;
use crate::sound::level::queued_one_shot_sound::QueuedOneShotSound;

/// Host one-shot sound player for a shown level, such as for actor footsteps. Opened once from the world
/// (`World::open_one_shot_sounds`), then played from the host's thread without waiting on render frames. Each sound is
/// read from the level source on first use on the calling thread and queued to start on the level's next sound frame.
/// It plays only into the level it was opened for; another level needs another.
pub struct WorldOneShotSounds {
  source: Arc<dyn WorldLevelSource>,
  /// One-shot sounds by reference, each read once.
  sounds: HashMap<String, WorldSound>,
  queue: Sender<QueuedOneShotSound>,
}

impl WorldOneShotSounds {
  /// Creates one-shot sounds for the level of `source`, queued on `queue`.
  pub(crate) fn new(source: Arc<dyn WorldLevelSource>, queue: Sender<QueuedOneShotSound>) -> Self {
    Self {
      source,
      sounds: HashMap::new(),
      queue,
    }
  }

  /// Plays `one_shot` on the level's next sound frame. Missing files and one-shot sounds played after the level was
  /// released play nothing.
  pub fn play(&mut self, one_shot: WorldOneShotSound) {
    let sound: WorldSound = match self.sounds.get(&one_shot.reference) {
      Some(sound) => sound.clone(),
      None => {
        let sound: WorldSound = self.source.read_sound(&one_shot.reference);

        self.sounds.insert(one_shot.reference.clone(), sound.clone());

        sound
      }
    };

    // The level is gone once nothing takes its one-shot sounds; a sound for it has nowhere to play.
    let _ = self.queue.send(QueuedOneShotSound { one_shot, sound });
  }
}
