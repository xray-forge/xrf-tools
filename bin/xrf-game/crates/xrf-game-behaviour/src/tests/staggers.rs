//! Hits that build up until a creature staggers.

use std::sync::Arc;
use std::time::Duration;

use xrf_collections::BTreeMap;
use xrf_definition::{DefinitionLayer, DefinitionSource};
use xrf_game_contract::fixtures::damage_type_fixtures::damage_type;
use xrf_game_contract::{BodyZoneDefinition, BodyZones, Hit};
use xrf_game_definition::{DefinitionKinds, DefinitionLoader};
use xrf_game_loop::LoopTime;
use xrf_game_objects::{EntityName, ObjectId};
use xrf_game_world::{Online, RandomStreams, Store};
use xrf_math::glam::Vec3;

use crate::reaction::creature_stagger_definition::CreatureStaggerDefinition;
use crate::reaction::stagger::Stagger;
use crate::reaction::stagger_context::StaggerContext;
use crate::reaction::staggers::Staggers;
use crate::tests::fixtures::Scene;

const STEP: Duration = Duration::from_millis(100);

const DEFINITIONS: &str = "\
[body_zone.head]\nbones = bip01_neck, bip01_head\n\
[creature_stagger.stalker]\nthreshold = 1\nrecovery = 0.5\n\
[creature_stagger.stalker.parts]\n1.zones = head\n1.motion = norm_critical_hit_head_\n\
2.bones = bip01_spine\n2.motion = norm_critical_hit_torso_\n\
[creature_stagger.boar]\nthreshold = 0.4\n\
[creature_stagger.boar.parts]\n1.bones = bip01_head\n1.motion = critical_hit_head_0\n";

fn read(text: &str) -> (BTreeMap<String, Arc<CreatureStaggerDefinition>>, Vec<String>) {
  let mut loader: DefinitionLoader = DefinitionLoader::new(
    DefinitionKinds::default()
      .with::<BodyZoneDefinition>()
      .with::<CreatureStaggerDefinition>(),
    &[DefinitionLayer {
      files: vec![DefinitionSource {
        path: String::from("staggers.ltx"),
        bytes: text.as_bytes().to_vec(),
      }],
    }],
  );
  let staggers: BTreeMap<String, Arc<CreatureStaggerDefinition>> = {
    let zones: BodyZones = BodyZones::read(&mut loader);

    CreatureStaggerDefinition::read_all(&mut loader, &zones)
  };

  (staggers, loader.finish().iter().map(ToString::to_string).collect())
}

struct Room {
  scene: Scene,
  definitions: BTreeMap<EntityName, Arc<CreatureStaggerDefinition>>,
  staggers: Store<Stagger, Online>,
  random: RandomStreams,
}

impl Room {
  fn new() -> Self {
    Self {
      scene: Scene::new(),
      definitions: read(DEFINITIONS)
        .0
        .into_iter()
        .map(|(name, stagger)| (EntityName::new(&name), stagger))
        .collect(),
      staggers: Store::default(),
      random: RandomStreams::new(7),
    }
  }

  fn hit(target: u32, bone: Option<&str>, power: f32) -> Hit {
    Hit {
      bone: bone.map(String::from),
      damage_type: damage_type("bullet"),
      direction: Vec3::Z,
      ..Scene::hit(Scene::PLAYER, target, power)
    }
  }

  fn step(&mut self, tick: u64, hits: &[Hit], asked: &[u32], fallen: Option<u32>) {
    let asked: Vec<ObjectId> = asked.iter().copied().map(ObjectId::of_index).collect();

    Staggers::step(
      &LoopTime { tick, step: STEP },
      StaggerContext {
        definitions: &self.definitions,
        hits,
        asked: &asked,
        staggers: &mut self.staggers,
        objects: &self.scene.objects,
        random: &mut self.random,
        is_standing: &|id| Some(id.get_index()) != fallen,
        find_length: &|_, motion| motion.ends_with(['0', '1']).then_some(1.0),
      },
    );
  }

  fn find_motion(&self, creature: u32, tick: u64) -> Option<&str> {
    self
      .staggers
      .get(ObjectId::of_index(creature))?
      .find_motion(tick)
      .map(|motion| &**motion)
  }

  fn get_worn(&self, creature: u32) -> Option<f32> {
    self
      .staggers
      .get(ObjectId::of_index(creature))
      .map(|stagger| stagger.worn)
  }
}

#[test]
fn staggers_once_hits_close_together_wore_it_down_by_a_motion_of_the_bone_struck() {
  let mut room: Room = Room::new();

  room.step(0, &[Room::hit(1, Some("bip01_spine"), 0.6)], &[], None);
  assert_eq!((room.find_motion(1, 0), room.get_worn(1)), (None, Some(0.6)));

  room.step(1, &[Room::hit(1, Some("Bip01_Head"), 0.6)], &[], None);
  assert!(
    room
      .find_motion(1, 1)
      .is_some_and(|motion| ["norm_critical_hit_head_0", "norm_critical_hit_head_1"].contains(&motion)),
    "{:?}",
    room.find_motion(1, 1)
  );
  assert_eq!(room.get_worn(1), Some(0.0));

  room.step(5, &[Room::hit(1, Some("bip01_spine"), 0.6)], &[], None);
  assert_eq!(room.get_worn(1), Some(0.0), "worn no further while it staggers");
  assert!(room.find_motion(1, 10).is_some() && room.find_motion(1, 11).is_none());
}

/// A blast and a bite strike no bone.
#[test]
fn takes_a_hit_on_no_bone_as_one_on_the_torso() {
  let mut room: Room = Room::new();

  room.step(0, &[Room::hit(1, None, 1.0)], &[], None);

  assert!(
    room
      .find_motion(1, 0)
      .is_some_and(|motion| motion.starts_with("norm_critical_hit_torso_"))
  );
}

#[test]
fn gets_over_hits_far_apart() {
  let mut room: Room = Room::new();

  room.step(0, &[Room::hit(1, Some("bip01_spine"), 0.6)], &[], None);
  room.step(10, &[Room::hit(1, Some("bip01_spine"), 0.6)], &[], None);

  assert_eq!(room.find_motion(1, 10), None);
  assert!(room.get_worn(1).is_some_and(|worn| (worn - 0.7).abs() < 1e-5));
}

#[test]
fn staggers_one_asked_and_neither_the_dead_the_fallen_nor_one_of_no_stagger() {
  let mut room: Room = Room::new();
  let rat: u32 = room.scene.add("rat", 7);
  let boar: u32 = room.scene.add("boar", 8);

  room.scene.kill(2);
  room.step(
    0,
    &[
      Room::hit(rat, Some("bip01_head"), 9.0),
      Room::hit(boar, Some("bip01_head"), 0.5),
    ],
    &[1, 2, 3],
    Some(3),
  );

  assert!(
    room
      .find_motion(1, 0)
      .is_some_and(|motion| motion.starts_with("norm_critical_hit_torso_"))
  );
  assert_eq!(room.find_motion(boar, 0), Some("critical_hit_head_0"));
  assert_eq!([2, 3, rat].map(|id| room.get_worn(id)), [None; 3]);
}

#[test]
fn fails_a_bone_of_two_parts_and_a_part_of_none_and_warns_of_a_stagger_of_no_parts() {
  let (_, issues): (_, Vec<String>) = read(
    "[creature_stagger.dog]\nthreshold = 1\n[creature_stagger.dog.parts]\n1.bones = head\n1.motion = a\n\
     2.bones = Head\n2.motion = b\n3.motion = c\n\
     [creature_stagger.rat]\nthreshold = 1\n",
  );

  assert_eq!(issues.len(), 3, "{issues:?}");
  assert!(
    [
      "parts.2.bones: covers",
      "parts.3.bones: is missing",
      "warning: [creature_stagger.rat]"
    ]
    .iter()
    .all(|expected| issues.iter().any(|issue| issue.contains(expected))),
    "{issues:?}"
  );
}
