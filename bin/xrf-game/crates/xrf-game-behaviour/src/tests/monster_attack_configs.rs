use std::f32::consts::FRAC_PI_2;
use std::time::Duration;

use xrf_game_config::ConfigFile;
use xrf_game_contract::{Hit, HitKind, MovementHeading};
use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectId, ObjectPlace};
use xrf_math::glam::Vec3;

use crate::attack::attack_order::AttackOrder;
use crate::monster::attack_gait::AttackGait;
use crate::monster::attack_reach::AttackReach;
use crate::monster::monster_attack::MonsterAttack;
use crate::monster::monster_attack_config::MonsterAttackConfig;
use crate::monster::monster_attack_configs::MonsterAttackConfigs;
use crate::monster::monster_jump::MonsterJump;

fn configs() -> MonsterAttackConfigs {
  MonsterAttackConfigs::read(
    &ConfigFile::parse(
      "system.ltx",
      "[dog]\nattack_params = dog_attacks\njump_delay = 2000\njump_factor = 1.8\njump_min_distance = 3\n\
       jump_max_distance = 6\njump_max_angle = 0.6\njump_max_height = 2\njump_hit_trace_range = 1.7\n\
       [dog_attacks]\n$scheme = attacks\nstand_attack_0 = 0.5, 0.2, 100, 0, 0, 2, -0.7, 0.7, -5, 5, 1.5\n\
       stand_attack_1 = 0.5, 0.3\njump_ataka_02 = 0, 0.4, 150, 1, 0, 0, -1, 1, -1, 1, 2\n\
       [boar]\nattack_params = boar_attacks\n[boar_attacks]\nstand_attack_0 = 0, 1, 1800, 0, 1, 2, -1, 1, -1, 1, 3\n\
       [stalker]\ncost = 5\n",
    )
    .expect("the configs"),
  )
}

#[test]
fn reads_the_strikes_and_the_leap_of_each_monster_section() {
  let configs: MonsterAttackConfigs = configs();
  let dog: &MonsterAttackConfig = configs.get("dog").expect("the dog");
  let boar: &MonsterAttackConfig = configs.get("boar").expect("the boar");
  let jump: &MonsterJump = dog.jump.as_ref().expect("a dog leaps");

  assert_eq!(dog.strikes.len(), 1, "a broken row is passed over, as is the leap's");
  assert_eq!((dog.strikes[0].power, dog.strikes[0].impulse), (0.2, 100.0));
  assert_eq!(dog.strikes[0].direction, Vec3::Z);
  assert_eq!(dog.strikes[0].reach.pitch, -FRAC_PI_2..=FRAC_PI_2);
  assert_eq!((jump.delay, jump.haste), (Duration::from_secs(2), 1.8));
  assert_eq!((jump.strike.power, jump.reach.distance), (0.4, 1.7));
  assert!(boar.jump.is_none());
  assert!(!configs.contains("stalker"));
}

#[test]
fn reaches_no_farther_and_no_wider_than_its_angles_on_the_side_x_ray_counts_them() {
  // Half a radian to the left alone, for one facing +x, whose left is +z.
  let reach: AttackReach = AttackReach {
    distance: 2.0,
    yaw: 0.0..=0.5,
    pitch: -0.2..=0.5,
  };
  let heading: MovementHeading = MovementHeading::of(Vec3::X);

  for (offset, is_reached) in [
    (Vec3::new(1.5, 0.0, 0.3), true),
    (Vec3::new(1.5, 0.0, -0.3), false),
    (Vec3::new(1.5, 0.0, 1.2), false),
    (Vec3::new(2.5, 0.0, 0.3), false),
    (Vec3::new(1.5, 0.6, 0.3), true),
    (Vec3::new(1.5, -0.6, 0.3), false),
  ] {
    assert_eq!(reach.covers(heading, offset), is_reached, "{offset}");
  }
}

#[test]
fn leaps_from_between_its_distances_at_what_stands_ahead_and_about_as_high() {
  let configs: MonsterAttackConfigs = configs();
  let jump: &MonsterJump = configs.get("dog").and_then(|dog| dog.jump.as_ref()).expect("a leap");

  for (offset, can_reach) in [
    (Vec3::new(0.0, 0.0, 4.0), true),
    (Vec3::new(1.0, 1.5, 4.0), true),
    (Vec3::new(0.0, 0.0, 2.0), false),
    (Vec3::new(0.0, 0.0, 7.0), false),
    (Vec3::new(0.0, 2.5, 4.0), false),
    (Vec3::new(4.0, 0.0, 1.0), false),
    (Vec3::new(0.0, 0.0, -4.0), false),
  ] {
    assert_eq!(
      jump.can_reach(MovementHeading::default(), offset),
      can_reach,
      "{offset}"
    );
  }
}

#[test]
fn pushes_its_target_the_way_the_strike_names_turned_as_the_monster_faces() {
  let configs: MonsterAttackConfigs = configs();
  let hit: Hit = configs.get("boar").expect("the boar").strikes[0].create_hit(
    ObjectId::of_index(3),
    MovementHeading::of(Vec3::X),
    ObjectId::of_index(4),
  );
  let expected: Vec3 = Vec3::new(2.0, 1.0, 0.0).normalize();

  assert_eq!((hit.kind, hit.impulse), (HitKind::Wound, 1800.0));
  assert!(hit.direction.abs_diff_eq(expected, 1e-5), "{}", hit.direction);
}

#[test]
fn strikes_once_a_period_each_strike_of_its_gait_in_turn() {
  let configs: MonsterAttackConfigs = MonsterAttackConfigs::read(
    &ConfigFile::parse(
      "system.ltx",
      "[boar]\nattack_params = strikes\n[strikes]\nstand_attack_0 = 0, 1, 10, 0, 0, 1, -1, 1, -1, 1, 3\n\
       stand_attack_1 = 0, 1, 20, 0, 0, 1, -1, 1, -1, 1, 3\n\
       stand_attack_run_0 = 0, 1, 1800, 0, 0, 1, -1, 1, -1, 1, 3\n",
    )
    .expect("the configs"),
  );
  let target: ObjectId = ObjectId::of_index(4);
  let place: ObjectPlace = ObjectPlace {
    position: Vec3::ZERO,
    direction: ObjectPlace::get_facing(Vec3::Z),
    level: None,
    game_vertex: None,
    level_vertex: None,
  };
  let attack: MonsterAttack<'_> = MonsterAttack::new(
    configs.get("boar").expect("the boar"),
    ObjectId::of_index(3),
    place,
    target,
    Vec3::Z * 2.0,
  );
  let order: AttackOrder = AttackOrder::new(target, 100);
  let find = |tick: u64, gait: AttackGait| {
    attack
      .find_hit(
        &LoopTime {
          tick,
          step: Duration::from_millis(10),
        },
        &order,
        gait,
      )
      .map(|hit| hit.impulse)
  };

  assert_eq!(find(100, AttackGait::Standing), Some(10.0));
  assert_eq!(find(101, AttackGait::Standing), None);
  assert_eq!(find(150, AttackGait::Standing), Some(20.0));

  for tick in [100, 150, 200] {
    assert_eq!(find(tick, AttackGait::Running), Some(1800.0));
    assert_eq!(find(tick, AttackGait::InAir), None, "it leaps at nothing");
  }
}
