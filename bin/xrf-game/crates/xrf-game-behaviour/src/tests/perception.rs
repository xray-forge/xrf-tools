//! Holds what a step makes creatures remember of the tick's hits: who may remember and be remembered, one entry a
//! subject, and the oldest leaving at the section's cap.

use std::time::Duration;

use xrf_game_config::ConfigFile;
use xrf_game_contract::{Hit, HitKind};
use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectCreature, ObjectId, ObjectRecord, ObjectRegistry, ObjectSwitching};
use xrf_game_world::{Online, Store};
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

use crate::perception::creature_memory::CreatureMemory;
use crate::perception::perception::Perception;
use crate::perception::perception_configs::PerceptionConfigs;
use crate::perception::perception_context::PerceptionContext;
use crate::perception::sense::Sense;
use crate::perception::stimulus::Stimulus;

/// Creatures of a section remembering two strikers, the first the player, each standing as many metres along `+x` as
/// its place; every one lives and is online.
struct Scene {
  configs: PerceptionConfigs,
  objects: ObjectRegistry,
  memories: Store<CreatureMemory, Online>,
}

impl Scene {
  const PLAYER: u32 = 0;

  const SIZE: u16 = 6;

  fn new() -> Self {
    let mut objects: ObjectRegistry = ObjectRegistry::default();

    for index in 0..Self::SIZE {
      let id: ObjectId = Self::create(&mut objects, index);

      objects.set_creature(id, ObjectCreature { health: 1.0 });
    }

    Self {
      configs: PerceptionConfigs::read(
        &ConfigFile::parse(
          "system.ltx",
          "[stalker]\nDynamicHitCount = 2\n[numb]\nDynamicHitCount = 0\n",
        )
        .expect("the configs"),
      ),
      objects,
      memories: Store::default(),
    }
  }

  /// Makes an online object of the scene's section with no creature row, `index` metres along `+x`.
  fn create(objects: &mut ObjectRegistry, index: u16) -> ObjectId {
    let id: ObjectId = objects
      .create(
        ObjectRecord {
          section: String::from("stalker"),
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

  /// Steps perception at `tick` over `hits`, each its striker, its target and its power, with `dead` told dead.
  fn step(&mut self, tick: u64, hits: &[(u32, u32, f32)], dead: &[u32]) {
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
        dead: &dead,
        memories: &mut self.memories,
      },
    );
  }

  fn kill(&mut self, creature: u32) {
    self
      .objects
      .set_creature(ObjectId::of_index(creature), ObjectCreature { health: 0.0 });
  }

  /// Lists what `creature` remembers: each subject, its tick and its strength; `None` for one with no row.
  fn recall(&self, creature: u32) -> Option<Vec<(u32, u64, f32)>> {
    self.memories.get(ObjectId::of_index(creature)).map(|memory| {
      memory
        .stimuli
        .iter()
        .map(|known| (known.subject.get_index(), known.tick, known.strength))
        .collect()
    })
  }
}

#[test]
fn remembers_who_struck_when_where_and_how_hard() {
  let mut scene: Scene = Scene::new();

  scene.step(7, &[(3, 1, 0.4)], &[]);

  assert_eq!(
    scene.memories.get(ObjectId::of_index(1)),
    Some(&CreatureMemory {
      stimuli: vec![Stimulus {
        subject: ObjectId::of_index(3),
        sense: Sense::Hit,
        tick: 7,
        position: Vec3::new(3.0, 0.0, 0.0),
        strength: 0.4,
      }],
    })
  );
  assert_eq!(scene.memories.len(), 1, "the striker remembers nothing");
}

#[test]
fn gives_no_row_to_the_player_the_dead_the_offline_or_a_section_remembering_none() {
  let mut scene: Scene = Scene::new();

  scene.kill(2);
  scene.objects.take_offline(ObjectId::of_index(3));

  let numb: ObjectId = scene
    .objects
    .create(
      ObjectRecord {
        section: String::from("numb"),
        ..scene
          .objects
          .get_records()
          .get(ObjectId::of_index(1))
          .expect("a record")
          .clone()
      },
      None,
    )
    .expect("a free id");

  scene.objects.set_creature(numb, ObjectCreature { health: 1.0 });
  scene.objects.bring_online(numb, 0);
  scene.step(
    1,
    &[
      (4, Scene::PLAYER, 1.0),
      (4, 2, 1.0),
      (4, 3, 1.0),
      (4, numb.get_index(), 1.0),
    ],
    &[],
  );

  assert!(scene.memories.is_empty());
}

#[test]
fn remembers_a_dead_striker_but_neither_itself_nor_what_is_no_creature() {
  let mut scene: Scene = Scene::new();
  let anomaly: ObjectId = Scene::create(&mut scene.objects, Scene::SIZE);

  scene.step(1, &[(1, 1, 1.0), (anomaly.get_index(), 1, 1.0)], &[]);

  assert_eq!(scene.recall(1), None);

  scene.kill(2);
  scene.step(2, &[(2, 1, 1.0)], &[]);

  assert_eq!(scene.recall(1), Some(vec![(2, 2, 1.0)]));
}

#[test]
fn keeps_the_newest_of_a_subject_and_the_strongest_of_its_tick() {
  let mut scene: Scene = Scene::new();

  scene.step(1, &[(2, 1, 0.3), (2, 1, 0.9), (2, 1, 0.5)], &[]);

  assert_eq!(scene.recall(1), Some(vec![(2, 1, 0.9)]), "the strongest of the tick");

  scene.step(2, &[(2, 1, 0.1)], &[]);

  assert_eq!(scene.recall(1), Some(vec![(2, 2, 0.1)]), "the newest, though weaker");
}

#[test]
fn loses_the_oldest_to_a_new_subject_at_the_cap() {
  let mut scene: Scene = Scene::new();

  scene.step(1, &[(2, 1, 0.2)], &[]);
  scene.step(2, &[(3, 1, 0.3)], &[]);
  // Struck again, the first is no longer the oldest.
  scene.step(3, &[(2, 1, 0.2)], &[]);
  scene.step(4, &[(4, 1, 0.4)], &[]);

  assert_eq!(scene.recall(1), Some(vec![(2, 3, 0.2), (4, 4, 0.4)]));
}

#[test]
fn drops_the_row_of_a_creature_told_dead_unless_it_lives_again() {
  let mut scene: Scene = Scene::new();

  scene.step(1, &[(3, 1, 0.5), (3, 2, 0.5)], &[]);
  scene.kill(1);
  scene.step(2, &[(3, 1, 0.5)], &[1, 2]);

  assert_eq!(scene.recall(1), None);
  assert_eq!(scene.recall(2), Some(vec![(3, 1, 0.5)]), "revived before the step");
}
