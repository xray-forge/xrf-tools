use xrf_math::glam::Vec3;

use crate::hit::bullet_hit::BulletHit;
use crate::hit::bullet_hit_outcome::BulletHitOutcome;
use crate::shot::bullet_shot::BulletShot;
use crate::tests::fixtures::{BUSH, GROUND, Level, PLANK, STONE, Scene, shot};

fn outcomes(hits: &[BulletHit]) -> Vec<(u16, BulletHitOutcome)> {
  hits.iter().map(|hit| (hit.material, hit.outcome)).collect()
}

// Stone 10 m off is met within the first step; the round's 0.5 piercing falls short of the stone's 1.
#[test]
fn a_bullet_sticks_in_what_it_cannot_pierce() {
  let mut scene: Scene = Scene::new(Level::default().with_wall((10.0, STONE)).build());

  scene.fire(shot(Vec3::X)).run(1);

  assert_eq!(outcomes(&scene.hits), vec![(STONE, BulletHitOutcome::Stuck)]);

  let hit: &BulletHit = &scene.hits[0];

  assert!(hit.point.abs_diff_eq(Vec3::new(10.0, 1.0, 0.0), 1e-2), "{}", hit.point);
  assert!(hit.normal.abs_diff_eq(Vec3::NEG_X, 1e-4));
  assert!(hit.direction.abs_diff_eq(Vec3::X, 1e-3));
  // A hundredth of a second in it kept 99% of its speed, and gave all of it as impulse.
  assert!(hit.power < 0.5 && hit.power > 0.49, "{}", hit.power);
  assert!((hit.impulse - 100.0 * hit.power / 0.5).abs() < 1e-3, "{}", hit.impulse);
  assert!(scene.ballistics.get_bullets().is_empty());
}

// A bush passes the round untouched, and the stone behind it stops it.
#[test]
fn a_bullet_passes_what_every_round_passes() {
  let mut scene: Scene = Scene::new(Level::default().with_wall((4.0, BUSH)).with_wall((8.0, STONE)).build());

  scene.fire(shot(Vec3::X)).run(1);

  assert_eq!(
    outcomes(&scene.hits),
    vec![(BUSH, BulletHitOutcome::Passed), (STONE, BulletHitOutcome::Stuck)]
  );
  assert_eq!(scene.hits[0].impulse, 0.0);
}

// The round's 0.5 piercing keeps 60% of its speed through planks of 0.2, and the hit at the stone behind strikes the
// weaker for it.
#[test]
fn a_bullet_pierces_what_its_piercing_beats_and_slows() {
  let mut scene: Scene = Scene::new(Level::default().with_wall((4.0, PLANK)).with_wall((8.0, STONE)).build());

  scene.fire(shot(Vec3::X)).run(1);

  assert_eq!(
    outcomes(&scene.hits),
    vec![(PLANK, BulletHitOutcome::Pierced), (STONE, BulletHitOutcome::Stuck)]
  );

  let (plank, stone): (&BulletHit, &BulletHit) = (&scene.hits[0], &scene.hits[1]);

  assert!(
    (stone.power / plank.power - 0.6).abs() < 0.01,
    "{} then {}",
    plank.power,
    stone.power
  );
  assert!((plank.impulse - 100.0 * 0.4 * plank.power / 0.5).abs() < 1e-3);
}

// Fired down at the ground at a shallow angle, the round always glances off within the ten degrees it may turn, keeping
// half its speed, and flies on upward; it ricochets once at most.
#[test]
fn a_glancing_bullet_ricochets_once() {
  let mut scene: Scene = Scene::new(Level::default().with_ground().build());
  let glancing: BulletShot = shot(Vec3::new(1.0, -0.1, 0.0));

  scene.fire(glancing).run(1);

  assert_eq!(outcomes(&scene.hits), vec![(GROUND, BulletHitOutcome::Ricocheted)]);
  assert!(
    scene.hits[0].point.abs_diff_eq(Vec3::new(10.0, 0.0, 0.0), 0.1),
    "{}",
    scene.hits[0].point
  );

  let bullet = &scene.ballistics.get_bullets()[0];

  assert!(bullet.trajectory.start_velocity.y > 0.0);
  assert!(!bullet.is_ricochet_allowed);
  assert!((bullet.trajectory.start_velocity.length() / 900.0 - 0.5).abs() < 0.01);
}
