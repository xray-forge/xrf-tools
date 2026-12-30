use std::sync::Arc;
use std::time::Duration;

use xrf_collections::BTreeMap;
use xrf_definition::{DefinitionLayer, DefinitionSource};
use xrf_game_contract::fixtures::damage_type_fixtures::{damage_type, damage_type_names, damage_types};
use xrf_game_contract::{DamageTypes, Hit, MovementHeading};
use xrf_game_definition::{DefinitionKinds, DefinitionLoader, DefinitionReference, DefinitionValue};
use xrf_game_loop::LoopTime;
use xrf_game_objects::{ObjectId, ObjectPlace};
use xrf_math::glam::Vec3;

use crate::attack::attack_order::AttackOrder;
use crate::monster::attack_gait::AttackGait;
use crate::monster::attack_reach::AttackReach;
use crate::monster::creature_attack_definition::CreatureAttackDefinition;
use crate::monster::monster_attack::MonsterAttack;
use crate::monster::monster_jump::MonsterJump;
use crate::monster::monster_strike::MonsterStrike;
use crate::monster::strike_hit::StrikeHit;

fn strike(is_running: bool, impulse: f32, direction: Vec3) -> MonsterStrike {
  MonsterStrike {
    is_running,
    hit: StrikeHit {
      damage_type: DefinitionReference::parse("cut").expect("a name"),
      power: 1.0,
      impulse,
      direction,
    },
    reach: AttackReach {
      distance: 3.0,
      min_yaw: Some(-1.0),
      max_yaw: Some(1.0),
      min_pitch: None,
      max_pitch: None,
    },
  }
}

#[test]
fn fails_an_attack_whose_bounds_leave_nothing_between_them_and_warns_of_one_that_strikes_nothing() {
  let mut loader: DefinitionLoader = DefinitionLoader::new(
    DefinitionKinds::default().with::<CreatureAttackDefinition>(),
    &[DefinitionLayer {
      files: vec![DefinitionSource {
        path: String::from("attacks.ltx"),
        bytes: b"[creature_attack.dog.strikes]\n1.hit.damage_type = cut\n1.hit.power = 0.2\n1.hit.impulse = 100\n1.hit.direction = 0, 0, 2\n\
        1.reach.distance = 1.5\n1.reach.min_yaw = 0.7\n1.reach.max_yaw = 0.5\n\
        [creature_attack.dog.jump]\nmin_distance = 7\nmax_distance = 6\nmax_angle = 0.6\nstrike_distance = 1.7\n\
        hit.damage_type = cut\nhit.power = 0.4\nhit.impulse = 150\nhit.direction = 1, 0, 0\n[creature_attack.sheep]\n"
          .to_vec(),
      }],
    }],
  );
  let attacks: BTreeMap<String, Arc<CreatureAttackDefinition>> = CreatureAttackDefinition::read_all(&mut loader);
  let issues: Vec<String> = loader
    .finish_among(&damage_type_names())
    .iter()
    .map(ToString::to_string)
    .collect();

  assert_eq!(attacks.len(), 2);
  assert_eq!(issues.len(), 3, "{issues:?}");
  assert!(
    issues
      .iter()
      .any(|issue| issue.contains("warning: [creature_attack.sheep]")),
    "{issues:?}"
  );
  assert!(
    issues.iter().any(|issue| issue.contains("strikes.1.reach.max_yaw")),
    "{issues:?}"
  );
  assert!(
    issues.iter().any(|issue| issue.contains("jump.max_distance")),
    "{issues:?}"
  );
}

#[test]
fn reaches_no_farther_and_no_wider_than_its_angles_on_the_side_x_ray_counts_them() {
  // Half a radian to the left only; for a facing of +x, left is +z.
  let reach: AttackReach = AttackReach {
    distance: 2.0,
    min_yaw: Some(0.0),
    max_yaw: Some(0.5),
    min_pitch: Some(-0.2),
    max_pitch: Some(0.5),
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
  let jump: MonsterJump = MonsterJump {
    delay: 2.0,
    speed_factor: 1.8,
    min_distance: 3.0,
    max_distance: 6.0,
    max_angle: 0.6,
    max_height: Some(2.0),
    strike_distance: 1.7,
    hit: strike(false, 150.0, Vec3::X).hit,
  };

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
  let strike: StrikeHit = strike(false, 1800.0, Vec3::new(0.0, 1.0, 2.0)).hit;
  let create = |damage_types: &DamageTypes| {
    strike.create(
      ObjectId::of_index(3),
      MovementHeading::of(Vec3::X),
      ObjectId::of_index(4),
      damage_types,
    )
  };
  let hit: Hit = create(&damage_types()).expect("a hit");
  let expected: Vec3 = Vec3::new(2.0, 1.0, 0.0).normalize();

  assert_eq!((hit.damage_type, hit.impulse), (damage_type("cut"), 1800.0));
  assert!(hit.direction.abs_diff_eq(expected, 1e-5), "{}", hit.direction);
  assert_eq!(create(&DamageTypes::default()), None, "a type of another game");
}

#[test]
fn strikes_once_a_period_each_strike_of_its_gait_in_turn() {
  let definition: CreatureAttackDefinition = CreatureAttackDefinition {
    strikes: vec![
      strike(false, 10.0, Vec3::Z),
      strike(false, 20.0, Vec3::Z),
      strike(true, 1800.0, Vec3::Z),
    ],
    jump: None,
  };
  let target: ObjectId = ObjectId::of_index(4);
  let place: ObjectPlace = ObjectPlace {
    position: Vec3::ZERO,
    direction: ObjectPlace::get_facing(Vec3::Z),
    level: None,
    game_vertex: None,
  };
  let attack: MonsterAttack<'_> = MonsterAttack::new(&definition, ObjectId::of_index(3), place, target, Vec3::Z * 2.0);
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
        &damage_types(),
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
