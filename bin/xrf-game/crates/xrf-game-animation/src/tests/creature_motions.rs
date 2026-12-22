use std::sync::Arc;
use std::time::Duration;

use xrf_collections::BTreeMap;
use xrf_game_loop::LoopTime;
use xrf_game_objects::{
  ObjectCreature, ObjectId, ObjectPlace, ObjectRecord, ObjectRegistry, ObjectSwitching, TeleportCause,
};
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

use crate::gait::creature_gait::CreatureGait;
use crate::gait::creature_gaits::CreatureGaits;
use crate::gait::creature_kind::CreatureKind;
use crate::motion::animation_config::AnimationConfig;
use crate::motion::creature_cycle::CreatureCycle;
use crate::motion::creature_death_motions::CreatureDeathMotions;
use crate::motion::creature_motion::CreatureMotion;
use crate::motion::creature_motions::CreatureMotions;
use crate::motion::creature_motions_context::CreatureMotionsContext;
use crate::motion::motion_lead::MotionLead;
use crate::state::animation_stores::AnimationStores;
use crate::tests::fixture_motions::FixtureMotions;

/// The loop's step.
const STEP: Duration = Duration::from_millis(10);

/// Level the test creatures stand on.
const LEVEL: u8 = 1;

/// A stalker's gait: walking at 1.1 m/s, running at 3.
const STALKER: CreatureGait = CreatureGait {
  walk_speed: 1.1,
  run_speed: 3.0,
};

/// A dog's gait: walking at 1.45 m/s, running at 6.5.
const DOG: CreatureGait = CreatureGait {
  walk_speed: 1.45,
  run_speed: 6.5,
};

/// The game's seed.
const SEED: u64 = 7;

/// Motions of stalker, bandit and dog sections, only the stalker's naming death motions, two.
fn motions() -> FixtureMotions {
  FixtureMotions {
    config: AnimationConfig {
      gaits: Arc::new(CreatureGaits::new(BTreeMap::from([
        (String::from("stalker"), STALKER),
        (String::from("dog"), DOG),
        (String::from("bandit"), STALKER),
      ]))),
      deaths: Arc::new(CreatureDeathMotions::new(BTreeMap::from([(
        String::from("stalker"),
        vec![Arc::from("fall_front"), Arc::from("fall_back")],
      )]))),
    },
    stores: AnimationStores::default(),
  }
}

/// Creates an online living creature of `section` and `class` at the origin.
fn create(objects: &mut ObjectRegistry, section: &str, class: ClsId) -> ObjectId {
  let id: ObjectId = objects
    .create(
      ObjectRecord {
        section: String::from(section),
        name: String::from(section),
        class,
        position: Vec3::ZERO,
        direction: Vec3::ZERO,
        game_vertex: Some(0),
        level_vertex: Some(0),
        story_id: None,
        spawn_id: ObjectRecord::NO_SPAWN_ID,
        switching: ObjectSwitching::ByDistance,
      },
      Some(LEVEL),
    )
    .expect("an id");

  objects.set_creature(id, ObjectCreature { health: 1.0 });
  objects.bring_online(id, 0);

  id
}

/// Steps `motions` over `objects` on `tick`, handing it what the registry did first.
fn step(motions: &mut FixtureMotions, objects: &mut ObjectRegistry, tick: u64) {
  step_led(motions, objects, tick, None);
}

/// As [`step`], every creature playing what `lead` asks.
fn step_led(motions: &mut FixtureMotions, objects: &mut ObjectRegistry, tick: u64, lead: Option<&MotionLead>) {
  motions.stores.forget(&objects.take_lifecycle(), tick);
  CreatureMotions::step(
    &LoopTime {
      tick,
      ..LoopTime::new(STEP)
    },
    CreatureMotionsContext {
      config: &motions.config,
      stores: &mut motions.stores,
      objects,
      find_lead: &|_| lead.cloned(),
      seed: SEED,
    },
  );
}

/// Moves `id` by `offset`, as locomotion does.
fn shift(objects: &mut ObjectRegistry, id: ObjectId, offset: Vec3) {
  let place: ObjectPlace = objects.get_place(id).expect("a place");

  objects.move_to(
    id,
    ObjectPlace {
      position: place.position + offset,
      ..place
    },
  );
}

/// Steps `id` along `x` at `speed` metres a second from tick `from` for `ticks`, and returns its motion.
fn walk(
  motions: &mut FixtureMotions,
  objects: &mut ObjectRegistry,
  id: ObjectId,
  speed: f32,
  from: u64,
  ticks: u64,
) -> CreatureMotion {
  for tick in from..from + ticks {
    shift(objects, id, Vec3::new(speed * STEP.as_secs_f32(), 0.0, 0.0));
    step(motions, objects, tick);
  }

  motions.get_motion(id).expect("a motion").clone()
}

/// Kills `id`, as a hit taking its health to the last chance does.
fn kill(objects: &mut ObjectRegistry, id: ObjectId) {
  objects.set_creature(id, ObjectCreature { health: 0.0 });
}

#[test]
fn a_dead_creature_falls_by_a_drawn_death_motion_and_holds_it() {
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let mut motions: FixtureMotions = motions();
  let id: ObjectId = create(&mut objects, "stalker", ClsId::AiStlS);

  walk(&mut motions, &mut objects, id, 3.0, 0, 10);
  kill(&mut objects, id);

  let fallen: CreatureMotion = walk(&mut motions, &mut objects, id, 3.0, 10, 1);
  let held: CreatureMotion = walk(&mut motions, &mut objects, id, 0.0, 11, 100);

  assert!(
    matches!(&fallen.cycle, CreatureCycle::Death(motion) if ["fall_front", "fall_back"].contains(&&**motion)),
    "{fallen:?}"
  );
  assert_eq!((fallen.started, fallen.rate), (10, 1.0));
  assert_eq!(held, fallen, "kept whatever the corpse does");

  let mut twin: ObjectRegistry = ObjectRegistry::default();
  let mut twin_motions: FixtureMotions = self::motions();
  let twin_id: ObjectId = create(&mut twin, "stalker", ClsId::AiStlS);

  kill(&mut twin, twin_id);
  step(&mut twin_motions, &mut twin, 10);

  assert_eq!(
    twin_motions.get_motion(twin_id).map(|motion| &motion.cycle),
    Some(&fallen.cycle),
    "drawn alike from the seed, creature and tick"
  );
}

#[test]
fn a_corpse_back_online_holds_the_death_motion_it_fell_by() {
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let mut motions: FixtureMotions = motions();
  let id: ObjectId = create(&mut objects, "stalker", ClsId::AiStlS);

  kill(&mut objects, id);
  step(&mut motions, &mut objects, 10);

  let fallen: CreatureMotion = motions.get_motion(id).expect("a death motion").clone();

  objects.take_offline(id);
  step(&mut motions, &mut objects, 11);
  assert!(motions.get_motion(id).is_none(), "an offline corpse draws nothing");

  objects.bring_online(id, 500);
  step(&mut motions, &mut objects, 500);

  assert_eq!(motions.get_motion(id), Some(&fallen));
}

#[test]
fn a_section_naming_no_death_motion_falls_by_its_kinds_own() {
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let mut motions: FixtureMotions = motions();
  let bandit: ObjectId = create(&mut objects, "bandit", ClsId::AiStlS);
  let dog: ObjectId = create(&mut objects, "dog", ClsId::SmDogS);

  kill(&mut objects, bandit);
  kill(&mut objects, dog);
  step(&mut motions, &mut objects, 3);

  let bandit: &CreatureMotion = motions.get_motion(bandit).expect("a motion");
  let dog: &CreatureMotion = motions.get_motion(dog).expect("a motion");

  assert_eq!(bandit.get_motions(), [("norm_death_0", Some("norm_death_0"))]);
  assert_eq!(dog.get_motions(), [("stand_die_0", Some("death_init"))]);
  assert_eq!(dog.started, 3);
}

#[test]
fn a_creature_brought_back_to_life_walks_again() {
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let mut motions: FixtureMotions = motions();
  let id: ObjectId = create(&mut objects, "dog", ClsId::SmDogS);

  kill(&mut objects, id);
  step(&mut motions, &mut objects, 0);
  objects.set_creature(id, ObjectCreature { health: 1.0 });

  let walking: CreatureMotion = walk(&mut motions, &mut objects, id, 1.45, 1, 2);

  assert_eq!((walking.cycle, walking.started), (CreatureCycle::Walk, 1));
}

#[test]
fn a_standing_creature_idles_from_its_first_step() {
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let mut motions: FixtureMotions = motions();
  let id: ObjectId = create(&mut objects, "stalker", ClsId::AiStlS);

  step(&mut motions, &mut objects, 5);
  step(&mut motions, &mut objects, 6);

  assert_eq!(
    motions.get_motion(id),
    Some(&CreatureMotion::begin(
      CreatureKind::Stalker,
      CreatureCycle::Idle,
      5,
      1.0
    ))
  );
}

#[test]
fn chooses_the_cycle_by_speed_and_begins_it_when_it_changes() {
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let mut motions: FixtureMotions = motions();
  let id: ObjectId = create(&mut objects, "stalker", ClsId::AiStlS);

  step(&mut motions, &mut objects, 0);

  let walking: CreatureMotion = walk(&mut motions, &mut objects, id, 1.1, 1, 50);
  let running: CreatureMotion = walk(&mut motions, &mut objects, id, 3.0, 51, 10);
  let stopped: CreatureMotion = walk(&mut motions, &mut objects, id, 0.0, 61, 1);

  assert_eq!(
    (walking.cycle, walking.started, walking.rate),
    (CreatureCycle::Walk, 1, 1.0)
  );
  assert_eq!((running.cycle, running.started), (CreatureCycle::Run, 51));
  assert_eq!((stopped.cycle, stopped.started), (CreatureCycle::Idle, 61));
}

#[test]
fn plays_a_monster_at_its_speed_over_its_sections() {
  let walking: (CreatureCycle, f32) = CreatureMotions::choose_cycle(CreatureKind::Monster, &DOG, 1.45);
  let slow: (CreatureCycle, f32) = CreatureMotions::choose_cycle(CreatureKind::Monster, &DOG, 0.29);
  let running: (CreatureCycle, f32) = CreatureMotions::choose_cycle(CreatureKind::Monster, &DOG, 5.2);
  let stalker: (CreatureCycle, f32) = CreatureMotions::choose_cycle(CreatureKind::Stalker, &STALKER, 2.5);

  assert_eq!(walking, (CreatureCycle::Walk, 1.0));
  // A fifth of its walking speed plays half again as fast.
  assert_eq!(slow.0, CreatureCycle::Walk);
  assert!((slow.1 - 0.7).abs() < 1e-6, "{slow:?}");
  assert_eq!(running.0, CreatureCycle::Run);
  assert!((running.1 - 0.8).abs() < 1e-6, "{running:?}");
  assert_eq!(stalker, (CreatureCycle::Run, 1.0));
}

#[test]
fn keeps_how_far_a_cycle_played_when_its_rate_changes() {
  let mut motion: CreatureMotion = CreatureMotion::begin(CreatureKind::Monster, CreatureCycle::Walk, 100, 1.0);

  motion.set_rate(2.0, 200, STEP);

  assert_eq!(motion.started, 100);
  assert!((motion.get_played(200, STEP) - 1.0).abs() < 1e-6);
  assert!((motion.get_played(250, STEP) - 2.0).abs() < 1e-6);
}

#[test]
fn a_placed_creature_stands_for_the_step() {
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let mut motions: FixtureMotions = motions();
  let id: ObjectId = create(&mut objects, "stalker", ClsId::AiStlS);

  step(&mut motions, &mut objects, 0);

  let place: ObjectPlace = objects.get_place(id).expect("a place");

  objects.teleport_to(
    id,
    ObjectPlace {
      position: Vec3::new(100.0, 0.0, 0.0),
      ..place
    },
    TeleportCause::Pose,
  );
  step(&mut motions, &mut objects, 1);

  assert_eq!(
    motions.get_motion(id).map(|motion| &motion.cycle),
    Some(&CreatureCycle::Idle)
  );
}

#[test]
fn leaves_out_what_does_not_walk_and_forgets_what_goes_offline() {
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let mut motions: FixtureMotions = motions();
  let dog: ObjectId = create(&mut objects, "dog", ClsId::SmDogS);
  let unknown: ObjectId = create(&mut objects, "snork", ClsId::SmDogS);
  let item: ObjectId = create(&mut objects, "stalker", ClsId::WpAk74);

  step(&mut motions, &mut objects, 0);

  assert!(motions.get_motion(dog).is_some());
  assert!(motions.get_motion(unknown).is_none());
  assert!(motions.get_motion(item).is_none());

  objects.take_offline(dog);
  step(&mut motions, &mut objects, 1);

  assert!(motions.stores.motions.is_empty());
}

#[test]
fn one_led_holds_its_pose_staggers_from_the_start_and_goes_by_its_speed_again() {
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let mut motions: FixtureMotions = motions();
  let id: ObjectId = create(&mut objects, "stalker", ClsId::AiStlS);
  let walked: CreatureMotion = walk(&mut motions, &mut objects, id, 1.1, 0, 10);

  step_led(&mut motions, &mut objects, 10, Some(&MotionLead::Hold));

  let held: CreatureMotion = motions.get_motion(id).expect("a motion").clone();

  assert_eq!((&held.cycle, held.is_held()), (&walked.cycle, true));
  assert_eq!(
    held.get_played(500, STEP),
    walked.get_played(10, STEP),
    "it plays no further"
  );

  let stagger: MotionLead = MotionLead::Stagger(Arc::from("critical_hit_torso_0"));

  step_led(&mut motions, &mut objects, 11, Some(&stagger));
  step_led(&mut motions, &mut objects, 12, Some(&stagger));

  let staggered: CreatureMotion = motions.get_motion(id).expect("a motion").clone();

  assert_eq!(staggered.get_motions(), [("critical_hit_torso_0", None)]);
  assert_eq!((staggered.started, staggered.rate), (11, 1.0));

  step(&mut motions, &mut objects, 13);
  assert_eq!(
    motions.get_motion(id).map(|motion| &motion.cycle),
    Some(&CreatureCycle::Idle)
  );
}
