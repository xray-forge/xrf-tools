//! Creatures standing in a row, stepped over hits and sounds given by their indexes.

use std::sync::Arc;
use std::time::Duration;

use xrf_game_config::ConfigFile;
use xrf_game_contract::{Hit, HitKind, SoundCue, SoundKind};
use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectCreature, ObjectId, ObjectRecord, ObjectRegistry, ObjectSwitching};
use xrf_game_sound::SoundRangeCache;
use xrf_game_sound::fixtures::fixture_sound_ranges::FixtureSoundRanges;
use xrf_game_world::{Online, Store};
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

use crate::perception::creature_memory::CreatureMemory;
use crate::perception::perception::Perception;
use crate::perception::perception_configs::PerceptionConfigs;
use crate::perception::perception_context::PerceptionContext;

/// Creatures of a section remembering two strikers and three sounds, the first the player, each standing as
/// many metres along `+x` as its place; every one lives and is online. Sound [`Scene::SOUND`] carries 4 m to them,
/// [`Scene::FAINT`] a tenth of one.
pub(crate) struct Scene {
  pub(crate) configs: PerceptionConfigs,
  pub(crate) objects: ObjectRegistry,
  pub(crate) memories: Store<CreatureMemory, Online>,
  pub(crate) sound_ranges: SoundRangeCache,
}

impl Scene {
  pub(crate) const PLAYER: u32 = 0;

  pub(crate) const SIZE: u16 = 6;

  pub(crate) const SOUND: &'static str = "sound";

  pub(crate) const FAINT: &'static str = "faint";

  pub(crate) fn new() -> Self {
    let mut objects: ObjectRegistry = ObjectRegistry::default();

    for index in 0..Self::SIZE {
      let id: ObjectId = Self::create(&mut objects, "stalker", index);

      objects.set_creature(id, ObjectCreature { health: 1.0 });
    }

    Self {
      configs: PerceptionConfigs::read(
        &ConfigFile::parse(
          "system.ltx",
          "[stalker]\nDynamicHitCount = 2\nDynamicSoundsCount = 3\n\
           [numb]\nDynamicHitCount = 0\nDynamicSoundsCount = 0\n\
           [boar]\nSoundThreshold = 0.5\nmax_hear_dist = 2\n",
        )
        .expect("the configs"),
      ),
      objects,
      memories: Store::default(),
      sound_ranges: SoundRangeCache::new(Arc::new(FixtureSoundRanges::new([
        (Self::SOUND, 4.0),
        (Self::FAINT, 0.1),
      ]))),
    }
  }

  /// Adds a living online creature of `section`, `index` metres along `+x`, and returns its index.
  pub(crate) fn add(&mut self, section: &str, index: u16) -> u32 {
    let id: ObjectId = Self::create(&mut self.objects, section, index);

    self.objects.set_creature(id, ObjectCreature { health: 1.0 });

    id.get_index()
  }

  /// Makes an online object of `section` with no creature row, `index` metres along `+x`.
  pub(crate) fn create(objects: &mut ObjectRegistry, section: &str, index: u16) -> ObjectId {
    let id: ObjectId = objects
      .create(
        ObjectRecord {
          section: String::from(section),
          name: format!("object_{index}"),
          class: ClsId::AiStlS,
          position: Vec3::X * f32::from(index),
          direction: Vec3::ZERO,
          game_vertex: None,
          level_vertex: None,
          story_id: None,
          spawn_id: index,
          switching: ObjectSwitching::ByDistance,
        },
        None,
      )
      .expect("a free id");

    objects.bring_online(id, 0);

    id
  }

  /// The sound `reference` of `kind` creature `maker` makes at `volume`, 2 m along `+x` wherever it stands.
  pub(crate) fn cue(maker: u32, kind: SoundKind, reference: &str, volume: f32) -> SoundCue {
    SoundCue {
      kind,
      reference: String::from(reference),
      object: ObjectId::of_index(maker),
      position: Vec3::X * 2.0,
      volume,
    }
  }

  /// Steps perception at `tick` over `cues` alone.
  pub(crate) fn step_sounds(&mut self, tick: u64, cues: &[SoundCue]) {
    self.step_all(tick, &[], cues, &[]);
  }

  /// Steps perception at `tick` over `hits`, each its striker, its target and its power, with `dead` told dead.
  pub(crate) fn step(&mut self, tick: u64, hits: &[(u32, u32, f32)], dead: &[u32]) {
    self.step_all(tick, hits, &[], dead);
  }

  fn step_all(&mut self, tick: u64, hits: &[(u32, u32, f32)], cues: &[SoundCue], dead: &[u32]) {
    let hits: Vec<Hit> = hits
      .iter()
      .map(|(owner, target, power)| Hit {
        target: ObjectId::of_index(*target),
        owner: ObjectId::of_index(*owner),
        weapon: None,
        bone: None,
        kind: HitKind::Strike,
        power: *power,
        armor_piercing: 0.0,
        direction: Vec3::ZERO,
        impulse: 0.0,
      })
      .collect();
    let dead: Vec<ObjectId> = dead.iter().copied().map(ObjectId::of_index).collect();

    Perception::step(
      &LoopTime {
        tick,
        step: Duration::from_millis(10),
      },
      PerceptionContext {
        configs: &self.configs,
        objects: &self.objects,
        player: ObjectId::of_index(Self::PLAYER),
        hits: &hits,
        cues: &cues.iter().collect::<Vec<&SoundCue>>(),
        sound_ranges: &mut self.sound_ranges,
        dead: &dead,
        memories: &mut self.memories,
      },
    );
  }

  pub(crate) fn kill(&mut self, creature: u32) {
    self
      .objects
      .set_creature(ObjectId::of_index(creature), ObjectCreature { health: 0.0 });
  }

  /// Lists what `creature` remembers: each subject, its tick and its strength; `None` for one with no row.
  pub(crate) fn recall(&self, creature: u32) -> Option<Vec<(u32, u64, f32)>> {
    self.memories.get(ObjectId::of_index(creature)).map(|memory| {
      memory
        .stimuli
        .iter()
        .map(|known| (known.subject.get_index(), known.tick, known.strength))
        .collect()
    })
  }

  /// Lists what `creature` remembers hearing or being struck by: each sense's name, its subject and its strength.
  pub(crate) fn recall_senses(&self, creature: u32) -> Vec<(&'static str, u32, f32)> {
    self
      .memories
      .get(ObjectId::of_index(creature))
      .iter()
      .flat_map(|memory| &memory.stimuli)
      .map(|known| (known.sense.get_name(), known.subject.get_index(), known.strength))
      .collect()
  }
}
