//! Checks whom a strike hits among bodies and the level's faces.

use std::f32::consts::FRAC_PI_4;

use xrf_game_contract::{DamageTypeKind, ShotAim, Strike, StrikeHit, StrikeReach};
use xrf_game_definition::{DefinitionReference, DefinitionValue};
use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;
use xrf_physics::PhysicsWorld;

use crate::config::bullet_materials::BulletMaterials;
use crate::strike::strike_context::StrikeContext;
use crate::strike::strikes::Strikes;
use crate::tests::fixtures::{BUSH, GROUND, Level, STONE, SphereBodies, SphereBody, materials};

const STRIKER: u32 = 1;

fn id(index: u32) -> ObjectId {
  ObjectId::new(index, 0).expect("an id")
}

/// Creates a body a tenth of a metre around `x` and `z` at the height of the eye.
fn body(index: u32, x: f32, z: f32) -> SphereBody {
  SphereBody {
    object: id(index),
    center: Vec3::new(x, 1.0, z),
    radius: 0.1,
    material: STONE,
  }
}

/// Creates a strike from a metre above the origin along `x`: 2 m, 45 degrees to each side, each target taking half of
/// the last.
fn strike(max_targets: u8) -> Strike {
  Strike {
    striker: id(STRIKER),
    weapon: id(2),
    aim: ShotAim {
      origin: Vec3::Y,
      direction: Vec3::X,
    },
    reach: StrikeReach {
      distance: 2.0,
      min_yaw: Some(-FRAC_PI_4),
      max_yaw: Some(FRAC_PI_4),
      min_pitch: None,
      max_pitch: None,
    },
    hit: StrikeHit {
      damage_type: DefinitionReference::<DamageTypeKind>::parse("cut").expect("a name"),
      power: 1.0,
      impulse: 1.0,
      direction: Vec3::Z,
    },
    max_targets,
    next_target_share: 0.5,
  }
}

/// Lists the bodies among `bodies` that `strike` hits in the level of `physics`, with the share that each takes.
fn list_struck(strike: &Strike, bodies: Vec<SphereBody>, physics: &PhysicsWorld) -> Vec<(ObjectId, f32)> {
  let materials: BulletMaterials = materials();

  Strikes::find_targets(
    strike,
    StrikeContext {
      materials: &materials,
      physics,
      targets: &SphereBodies(bodies),
    },
  )
  .expect("a strike")
  .iter()
  .map(|target| (target.target.object, target.share))
  .collect()
}

#[test]
fn a_strike_hits_what_is_straight_ahead_then_those_nearest_the_aim_each_for_less() {
  let physics: PhysicsWorld = Level::default().with_ground().build();
  let list = |max_targets: u8| {
    list_struck(
      &strike(max_targets),
      vec![
        body(STRIKER, 0.2, 0.0),
        body(3, 1.5, 0.9),
        body(4, 1.5, -0.4),
        body(5, 1.9, 0.0),
        body(6, 2.5, 0.5),
        body(7, 0.5, 1.5),
        body(8, -1.0, 0.0),
      ],
      &physics,
    )
  };

  assert_eq!(list(1), [(id(5), 1.0)]);
  assert_eq!(list(2), [(id(5), 1.0), (id(4), 0.5)]);
  assert_eq!(
    list(9),
    [(id(5), 1.0), (id(4), 0.5), (id(3), 0.25)],
    "too far, too far aside and behind it hits nobody"
  );
}

#[test]
fn a_body_straight_ahead_is_hit_where_the_aim_meets_it_and_others_by_the_centre_of_a_part() {
  let physics: PhysicsWorld = Level::default().with_ground().build();
  let large = |x: f32, z: f32| SphereBody {
    radius: 0.5,
    ..body(5, x, z)
  };

  assert_eq!(list_struck(&strike(3), vec![large(2.3, 0.0)], &physics), [(id(5), 1.0)]);
  assert_eq!(list_struck(&strike(3), vec![large(2.3, 0.6)], &physics), []);
}

#[test]
fn a_wall_stops_a_strike_and_a_bush_does_not() {
  for (material, struck) in [
    (STONE, vec![]),
    (GROUND, vec![]),
    (BUSH, vec![(id(5), 1.0), (id(4), 0.5)]),
  ] {
    let physics: PhysicsWorld = Level::default().with_ground().with_wall(1.0, material).build();

    assert_eq!(
      list_struck(&strike(3), vec![body(4, 1.5, -0.4), body(5, 1.5, 0.0)], &physics),
      struck,
      "material {material}"
    );
  }
}
