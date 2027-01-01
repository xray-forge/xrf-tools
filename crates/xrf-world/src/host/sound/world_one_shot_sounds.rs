use std::sync::Arc;
use std::sync::mpsc::Sender;

use xrf_collections::HashMap;

use crate::host::sound::world_one_shot_sound::WorldOneShotSound;
use crate::host::sound::world_sound::WorldSound;
use crate::host::world_level_source::WorldLevelSource;
use crate::sound::level::one_shot_request::OneShotRequest;

/// Player of host one-shot sounds for one level, opened by `World::open_one_shot_sounds`.
///
/// It plays from the host's thread without waiting on render frames. Each sound is read from the level source on first
/// use, on the calling thread, and starts on the level's next sound frame. Another level needs its own player.
pub struct WorldOneShotSounds {
  source: Arc<dyn WorldLevelSource>,
  /// One-shot sounds by reference, each read once.
  sounds: HashMap<String, WorldSound>,
  queue: Sender<OneShotRequest>,
}

impl WorldOneShotSounds {
  /// Creates a player for the level of `source` that queues its requests on `queue`.
  pub(crate) fn new(source: Arc<dyn WorldLevelSource>, queue: Sender<OneShotRequest>) -> Self {
    Self {
      source,
      sounds: HashMap::new(),
      queue,
    }
  }

  /// Plays `one_shot` on the level's next sound frame; nothing plays for a missing file or a released level.
  pub fn play(&mut self, one_shot: WorldOneShotSound) {
    let mut sound: WorldSound = match self.sounds.get(&one_shot.reference) {
      Some(sound) => sound.clone(),
      None => {
        let sound: WorldSound = self.source.read_sound(&one_shot.reference);

        self.sounds.insert(one_shot.reference.clone(), sound.clone());

        sound
      }
    };

    if let Some(settings) = one_shot.settings {
      sound = sound.with_settings(settings);
    }

    // Sending fails once the level is gone, when the sound has nowhere to play.
    let _ = self.queue.send(OneShotRequest::Play { one_shot, sound });
  }

  /// Ends every one-shot sound the level's hosts played before this call, on the level's next sound frame.
  pub fn stop_all(&self) {
    // Sending fails once the level is gone, and its sounds with it.
    let _ = self.queue.send(OneShotRequest::StopAll);
  }
}
