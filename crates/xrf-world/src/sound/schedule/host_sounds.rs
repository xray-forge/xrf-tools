use std::sync::Arc;
use std::time::Duration;

use xrf_collections::{HashMap, HashSet};
use xrf_engine_target::XrayEngine;
use xrf_math::glam::Vec3;
use xrf_renderer_contract::EngineSpace;
use xrf_streaming::LoadWorkers;

use crate::host::object::world_effect_key::WorldEffectKey;
use crate::host::object::world_host_sustained_sound::WorldHostSustainedSound;
use crate::host::sound::world_sound::WorldSound;
use crate::host::world_level_read::WorldLevelRead;
use crate::host::world_level_source::WorldLevelSource;
use crate::level::loading::loader_once::LoaderOnce;
use crate::sound::emitters::sound_emitters::SoundEmitters;
use crate::sound::emitters::sound_play::SoundPlay;
use crate::sound::schedule::hosted_sound::HostedSound;

/// Looped sounds of a host, each playing while it is listed.
pub(crate) struct HostSounds {
  source: Arc<dyn WorldLevelSource>,
  workers: LoadWorkers,
  /// Reads that run, by reference.
  pending: HashMap<Arc<str>, LoaderOnce<WorldSound>>,
  /// Recordings by reference, each read once.
  read: HashMap<Arc<str>, WorldSound>,
  /// Emitter of each listed sound that started; `None` for one whose file plays nothing.
  playing: HashMap<WorldEffectKey, Option<u64>>,
}

impl HostSounds {
  /// Creates the sounds of a host, read from `source` on `workers`.
  pub(crate) fn new(source: &Arc<dyn WorldLevelSource>, workers: &LoadWorkers) -> Self {
    Self {
      source: Arc::clone(source),
      workers: workers.clone(),
      pending: HashMap::new(),
      read: HashMap::new(),
      playing: HashMap::new(),
    }
  }

  /// Reads the recordings not read yet from `source`, a newer source of the same level.
  pub(crate) fn reload(&mut self, source: &Arc<dyn WorldLevelSource>) {
    self.source = Arc::clone(source);
  }

  /// Starts every listed sound anew at the next update, after all emitters were dropped.
  pub(crate) fn restart(&mut self) {
    self.playing.clear();
  }

  /// Starts the sounds new in `hosted` once they are read, moves the others with their anchors and fades out those no
  /// longer listed, at `now` in the sound's time.
  pub(crate) fn update(
    &mut self,
    emitters: &mut SoundEmitters,
    engine: XrayEngine,
    hosted: &[HostedSound<'_>],
    now: Duration,
  ) {
    let listed: HashSet<WorldEffectKey> = hosted.iter().map(|hosted| hosted.sound.key).collect();

    self.playing.retain(|key, playing| {
      let is_listed: bool = listed.contains(key);

      if !is_listed && let Some(id) = playing {
        emitters.stop_deferred(*id, now);
      }

      is_listed
    });

    for HostedSound { sound, position } in hosted {
      if !self.playing.contains_key(&sound.key) {
        let Some(recording) = self.find(sound) else {
          continue;
        };
        let play: SoundPlay<'_> = SoundPlay {
          is_looped: true,
          ..SoundPlay::new(&recording, sound.kind, position.to_array(), now)
        };

        self.playing.insert(sound.key, emitters.play(engine, play));
      }

      if let Some(Some(id)) = self.playing.get(&sound.key) {
        let velocity: Vec3 = EngineSpace::mirror(sound.velocity);

        emitters.set_position(*id, position.to_array(), velocity.to_array());
      }
    }
  }

  /// Returns the recording of `sound` with its settings, or `None` while it is read, which this starts.
  fn find(&mut self, sound: &WorldHostSustainedSound) -> Option<WorldSound> {
    let reference: &Arc<str> = &sound.reference;

    if !self.read.contains_key(reference) {
      let pending: &mut LoaderOnce<WorldSound> = self.pending.entry(Arc::clone(reference)).or_insert_with(|| {
        let (source, reference): (Arc<dyn WorldLevelSource>, Arc<str>) =
          (Arc::clone(&self.source), Arc::clone(reference));

        LoaderOnce::spawn(
          &self.workers,
          "hosted sound",
          &self.source.launch_inputs(&self.workers, WorldLevelRead::Sounds),
          move || Some(source.read_sound(&reference)),
        )
      });
      let recording: WorldSound = pending.take()?;

      self.pending.remove(reference);
      self.read.insert(Arc::clone(reference), recording);
    }

    let recording: WorldSound = self.read.get(reference)?.clone();

    Some(match sound.settings {
      Some(settings) => recording.with_settings(settings),
      None => recording,
    })
  }
}
