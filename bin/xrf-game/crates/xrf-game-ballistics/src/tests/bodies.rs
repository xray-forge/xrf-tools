//! Holds how bullets meet bodies among the level's faces.

use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::hit::bullet_hit::BulletHit;
use crate::hit::bullet_hit_outcome::BulletHitOutcome;
use crate::target::bullet_target::BulletTarget;
use crate::tests::fixtures::{Level, PLANK, STONE, Scene, SphereBody, shot};

/// The id index of the fixtures' shooter.
const OWNER: u32 = 1;

fn body((index, x): (u32, f32), material: u16) -> SphereBody {
  SphereBody {
    object: ObjectId::new(index, 0).expect("an id"),
    center: Vec3::new(x, 1.0, 0.0),
    radius: 0.3,
    material,
  }
}

fn targets(hits: &[BulletHit]) -> Vec<(Option<BulletTarget>, u16, BulletHitOutcome)> {
  hits.iter().map(|hit| (hit.target, hit.material, hit.outcome)).collect()
}

fn target(index: u32) -> Option<BulletTarget> {
  Some(BulletTarget {
    object: ObjectId::new(index, 0).expect("an id"),
    bone: 0,
  })
}

// The body 5 m off is nearer than the wall, and its stone stops the round where it enters, facing back along the way.
#[test]
fn a_bullet_strikes_a_body_before_the_wall_behind_it() {
  let mut scene: Scene = Scene::new(Level::default().with_wall((10.0, STONE)).build());

  scene.stand(body((5, 5.0), STONE)).fire(shot(Vec3::X)).run(1);

  assert_eq!(targets(&scene.hits), vec![(target(5), STONE, BulletHitOutcome::Stuck)]);

  let hit: &BulletHit = &scene.hits[0];

  assert!(hit.point.abs_diff_eq(Vec3::new(4.7, 1.0, 0.0), 1e-2), "{}", hit.point);
  assert!(hit.normal.abs_diff_eq(Vec3::NEG_X, 1e-3), "{}", hit.normal);
  assert!(scene.ballistics.get_bullets().is_empty());
}

// The round's piercing beats the body's planks, so it goes on to the wall.
#[test]
fn a_bullet_pierces_a_body_and_strikes_what_is_behind() {
  let mut scene: Scene = Scene::new(Level::default().with_wall((10.0, STONE)).build());

  scene.stand(body((5, 5.0), PLANK)).fire(shot(Vec3::X)).run(1);

  assert_eq!(
    targets(&scene.hits),
    vec![
      (target(5), PLANK, BulletHitOutcome::Pierced),
      (None, STONE, BulletHitOutcome::Stuck)
    ]
  );
}

// A body behind the wall is never reached.
#[test]
fn a_bullet_stopped_by_a_wall_spares_the_body_behind() {
  let mut scene: Scene = Scene::new(Level::default().with_wall((4.0, STONE)).build());

  scene.stand(body((5, 6.0), STONE)).fire(shot(Vec3::X)).run(1);

  assert_eq!(targets(&scene.hits), vec![(None, STONE, BulletHitOutcome::Stuck)]);
}

// The shooter's own body 2 m along the way is left out while the bullet has flown less than 3 m.
#[test]
fn a_bullet_leaves_its_shooter_near_it() {
  let mut scene: Scene = Scene::new(Level::default().with_wall((10.0, STONE)).build());

  scene.stand(body((OWNER, 2.0), STONE)).fire(shot(Vec3::X)).run(1);

  assert_eq!(targets(&scene.hits), vec![(None, STONE, BulletHitOutcome::Stuck)]);
}
