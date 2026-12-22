//! Has hits wear creatures down until they stagger, tick by tick.

use std::time::Duration;

use xrf_game_config::ConfigFile;
use xrf_game_contract::{Hit, HitKind};
use xrf_game_loop::LoopTime;
use xrf_game_objects::ObjectId;
use xrf_game_world::{Online, RandomStreams, Store};
use xrf_math::glam::Vec3;

use crate::reaction::stagger::Stagger;
use crate::reaction::stagger_configs::StaggerConfigs;
use crate::reaction::stagger_context::StaggerContext;
use crate::reaction::staggers::Staggers;
use crate::tests::fixtures::Scene;

/// Every tick is a tenth of a second.
const STEP: Duration = Duration::from_millis(100);

const CONFIGS: &str = "\
[stalker]\ncritical_wound_threshold = 1\ncritical_wound_decrease_quant = 0.5\nbody_parts_section_id = parts\n\
[parts]\nhead = head_bones\ntorso = torso_bones\n\
[head_bones]\nbip01_head\n\
[torso_bones]\nbip01_spine\nbip01_head\n\
[boar]\ncritical_wound_threshold = 0.4\ncritical_wound_bones_head = head_bones\n\
critical_wound_anim_head = critical_hit_head_0\n\
[rat]\ncritical_wound_threshold = -1\ncritical_wound_bones_head = head_bones\n\
critical_wound_anim_head = critical_hit_head_0\n";

/// Creatures of the perception scene with staggers of their own.
struct Room {
  scene: Scene,
  configs: StaggerConfigs,
  staggers: Store<Stagger, Online>,
  random: RandomStreams,
}

impl Room {
  fn new() -> Self {
    Self {
      scene: Scene::new(),
      configs: StaggerConfigs::read(&ConfigFile::parse("system.ltx", CONFIGS).expect("the configs")),
      staggers: Store::default(),
      random: RandomStreams::new(7),
    }
  }

  /// Steps on `tick` over hits of a creature, its bone and power, every creature standing but `fallen`. A motion plays
  /// for a second.
  fn step(&mut self, tick: u64, hits: &[(u32, Option<&str>, f32)], asked: &[u32], fallen: Option<u32>) {
    let hits: Vec<Hit> = hits
      .iter()
      .map(|(target, bone, power)| Hit {
        target: ObjectId::of_index(*target),
        owner: ObjectId::of_index(Scene::PLAYER),
        weapon: None,
        bone: bone.map(String::from),
        kind: HitKind::FireWound,
        power: *power,
        armor_piercing: 0.0,
        direction: Vec3::Z,
        impulse: 0.0,
      })
      .collect();
    let asked: Vec<ObjectId> = asked.iter().copied().map(ObjectId::of_index).collect();

    Staggers::step(
      &LoopTime { tick, step: STEP },
      StaggerContext {
        configs: &self.configs,
        hits: &hits,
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

  room.step(0, &[(1, Some("bip01_spine"), 0.6)], &[], None);
  assert_eq!((room.find_motion(1, 0), room.get_worn(1)), (None, Some(0.6)));

  room.step(1, &[(1, Some("Bip01_Head"), 0.6)], &[], None);
  assert!(
    room
      .find_motion(1, 1)
      .is_some_and(|motion| ["norm_critical_hit_head_0", "norm_critical_hit_head_1"].contains(&motion)),
    "{:?}",
    room.find_motion(1, 1)
  );
  assert_eq!(room.get_worn(1), Some(0.0));

  room.step(5, &[(1, Some("bip01_spine"), 0.6)], &[], None);
  assert_eq!(room.get_worn(1), Some(0.0), "worn no further while it staggers");
  assert!(room.find_motion(1, 10).is_some() && room.find_motion(1, 11).is_none());
}

/// A blast and a bite strike no bone.
#[test]
fn takes_a_hit_on_no_bone_as_one_on_the_torso() {
  let mut room: Room = Room::new();

  room.step(0, &[(1, None, 1.0)], &[], None);

  assert!(
    room
      .find_motion(1, 0)
      .is_some_and(|motion| motion.starts_with("norm_critical_hit_torso_"))
  );
}

#[test]
fn gets_over_hits_far_apart() {
  let mut room: Room = Room::new();

  room.step(0, &[(1, Some("bip01_spine"), 0.6)], &[], None);
  room.step(10, &[(1, Some("bip01_spine"), 0.6)], &[], None);

  assert_eq!(room.find_motion(1, 10), None);
  assert!(room.get_worn(1).is_some_and(|worn| (worn - 0.7).abs() < 1e-5));
}

#[test]
fn staggers_one_asked_and_neither_the_dead_the_fallen_nor_one_without_a_threshold() {
  let mut room: Room = Room::new();
  let rat: u32 = room.scene.add("rat", 7);
  let boar: u32 = room.scene.add("boar", 8);

  room.scene.kill(2);
  room.step(
    0,
    &[(rat, Some("bip01_head"), 9.0), (boar, Some("bip01_head"), 0.5)],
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
