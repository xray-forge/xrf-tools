//! Creatures standing in a row, with steps over hits and sounds given by their indexes.

use std::sync::Arc;
use std::time::Duration;

use xrf_collections::BTreeMap;
use xrf_game_contract::fixtures::damage_type_fixtures::damage_type;
use xrf_game_contract::{Hit, SoundCue, SoundKind, SoundReference};
use xrf_game_loop::LoopTime;
use xrf_game_objects::{EntityName, ObjectCreature, ObjectId, ObjectRecord, ObjectRegistry, ObjectSwitching};
use xrf_game_sound::SoundRangeCache;
use xrf_game_sound::fixtures::fixture_sound_ranges::FixtureSoundRanges;
use xrf_game_world::{Online, Store};
use xrf_math::glam::Vec3;

use crate::perception::creature_memory::CreatureMemory;
use crate::perception::creature_perception_definition::CreaturePerceptionDefinition;
use crate::perception::hearing::creature_hearing::CreatureHearing;
use crate::perception::hearing::sound_factors::SoundFactors;
use crate::perception::memory_capacity::MemoryCapacity;
use crate::perception::perception::Perception;
use crate::perception::perception_context::PerceptionContext;

/// Living online creatures of an entity that remembers two attackers and three sounds, the player first.
///
/// Each stands as many metres along `+x` as its index. Sound [`Scene::SOUND`] carries 4 m, and [`Scene::FAINT`] a tenth
/// of a metre.
pub(crate) struct Scene {
  pub(crate) definitions: BTreeMap<EntityName, Arc<CreaturePerceptionDefinition>>,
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
      definitions: BTreeMap::from(
        [
          (
            "stalker",
            MemoryCapacity { hits: 2, sounds: 3 },
            CreatureHearing {
              factors: SoundFactors {
                weapon: 10.0,
                ..SoundFactors::default()
              },
              ..CreatureHearing::default()
            },
          ),
          (
            "numb",
            MemoryCapacity { hits: 0, sounds: 0 },
            CreatureHearing::default(),
          ),
          (
            "boar",
            MemoryCapacity::default(),
            CreatureHearing {
              threshold: 0.5,
              max_distance: Some(2.0),
              is_shot_whole: true,
              ..CreatureHearing::default()
            },
          ),
        ]
        .map(|(entity, memory, hearing)| {
          (
            EntityName::new(entity),
            Arc::new(CreaturePerceptionDefinition { memory, hearing }),
          )
        }),
      ),
      objects,
      memories: Store::default(),
      sound_ranges: SoundRangeCache::new(Arc::new(FixtureSoundRanges::new([
        (Self::SOUND, 4.0),
        (Self::FAINT, 0.1),
      ]))),
    }
  }

  /// Adds a living online creature of `entity`, `index` metres along `+x`, and returns its index.
  pub(crate) fn add(&mut self, entity: &str, index: u16) -> u32 {
    let id: ObjectId = Self::create(&mut self.objects, entity, index);

    self.objects.set_creature(id, ObjectCreature { health: 1.0 });

    id.get_index()
  }

  /// Creates an online object of `entity` without a creature row, `index` metres along `+x`.
  pub(crate) fn create(objects: &mut ObjectRegistry, entity: &str, index: u16) -> ObjectId {
    let id: ObjectId = objects
      .create(
        ObjectRecord {
          entity: EntityName::new(entity),
          name: format!("object_{index}"),
          position: Vec3::X * f32::from(index),
          direction: Vec3::ZERO,
          game_vertex: None,
          placement: None,
          story_id: None,
          switching: ObjectSwitching::ByDistance,
          is_level_scoped: false,
        },
        None,
      )
      .expect("a free id");

    objects.bring_online(id, 0);

    id
  }

  /// Creates the cue of sound `reference` of `kind`, made by creature `maker` at `volume` and placed 2 m along `+x`.
  pub(crate) fn cue(maker: u32, kind: SoundKind, reference: &str, volume: f32) -> SoundCue {
    SoundCue {
      kind,
      reference: SoundReference::Definition(String::from(reference)),
      object: ObjectId::of_index(maker),
      position: Vec3::X * 2.0,
      volume,
    }
  }

  /// Returns a strike of `power` by `attacker` on `target`, on no bone.
  pub(crate) fn hit(attacker: u32, target: u32, power: f32) -> Hit {
    Hit {
      target: ObjectId::of_index(target),
      owner: ObjectId::of_index(attacker),
      weapon: None,
      bone: None,
      damage_type: damage_type("impact"),
      power,
      armor_piercing: 0.0,
      direction: Vec3::ZERO,
      impulse: 0.0,
    }
  }

  /// Runs a perception step at `tick` with only `cues`.
  pub(crate) fn step_sounds(&mut self, tick: u64, cues: &[SoundCue]) {
    self.step_all(tick, &[], cues, &[]);
  }

  /// Runs a perception step at `tick` with `hits` and with `dead` reported dead.
  pub(crate) fn step(&mut self, tick: u64, hits: &[Hit], dead: &[u32]) {
    self.step_all(tick, hits, &[], dead);
  }

  fn step_all(&mut self, tick: u64, hits: &[Hit], cues: &[SoundCue], dead: &[u32]) {
    let dead: Vec<ObjectId> = dead.iter().copied().map(ObjectId::of_index).collect();

    Perception::step(
      &LoopTime {
        tick,
        step: Duration::from_millis(10),
      },
      PerceptionContext {
        definitions: &self.definitions,
        objects: &self.objects,
        player: ObjectId::of_index(Self::PLAYER),
        hits,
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

  /// Lists the subject, tick and strength of each memory of `creature`, or `None` without a row.
  pub(crate) fn recall(&self, creature: u32) -> Option<Vec<(u32, u64, f32)>> {
    self.memories.get(ObjectId::of_index(creature)).map(|memory| {
      memory
        .stimuli
        .iter()
        .map(|known| (known.subject.get_index(), known.tick, known.strength))
        .collect()
    })
  }

  /// Lists the sense name, subject and strength of each memory of `creature`.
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
