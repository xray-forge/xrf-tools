use xrf_math::glam::Vec3;
use xrf_physics::PhysicsWorld;

use crate::config::ballistics_config::BallisticsConfig;
use crate::flight::bullet::Bullet;
use crate::shot::bullet_shot::BulletShot;
use crate::tests::fixtures::{Level, Scene, shot};

/// A world with no level, so bullets meet nothing and leave no box.
fn open_air() -> PhysicsWorld {
  PhysicsWorld::new().expect("a world")
}

// Thirty steps of a sixtieth fly half a second along the trajectory, the bullet's speed the trajectory's at the step
// before, as X-Ray takes it.
#[test]
fn a_bullet_flies_its_trajectory_a_step_at_a_time() {
  let mut scene: Scene = Scene::new(open_air());

  scene.fire(shot(Vec3::X)).run(30);

  let bullets: &[Bullet] = scene.ballistics.get_bullets();
  let config: BallisticsConfig = BallisticsConfig::default();

  assert_eq!(bullets.len(), 1);

  let bullet: &Bullet = &bullets[0];
  let elapsed: f32 = bullet.life_time;

  assert!((elapsed - 0.5).abs() < 1e-3, "{elapsed}");
  assert!(
    bullet
      .position
      .abs_diff_eq(bullet.trajectory.get_position(&config, elapsed), 1e-3)
  );
  assert!((bullet.speed - bullet.trajectory.get_velocity(&config, elapsed - 1.0 / 60.0).length()).abs() < 0.5);
  assert!(scene.hits.is_empty());
}

// The rifle round's 500 m are flown well within a second, and it falls out of the flight there.
#[test]
fn a_bullet_falls_out_past_its_range() {
  let mut scene: Scene = Scene::new(open_air());
  let short: BulletShot = BulletShot {
    range: 20.0,
    ..shot(Vec3::X)
  };

  scene.fire(short).run(1);
  assert_eq!(scene.ballistics.get_bullets().len(), 1, "15 m flown of 20");

  scene.run(1);
  assert!(scene.ballistics.get_bullets().is_empty());
  assert!(scene.hits.is_empty());
}

// The ground spans 20 m each way; a bullet fired along it over its edge leaves the level's box, open above.
#[test]
fn a_bullet_falls_out_of_the_levels_box() {
  let mut scene: Scene = Scene::new(Level::default().with_ground().build());

  scene.fire(shot(Vec3::NEG_Z)).run(2);
  assert_eq!(
    scene.ballistics.get_bullets().len(),
    1,
    "it stood in the box at the step's start"
  );

  scene.run(1);
  assert!(scene.ballistics.get_bullets().is_empty());

  scene.fire(shot(Vec3::Y)).run(10);
  assert_eq!(scene.ballistics.get_bullets().len(), 1, "the box is open above");
}

// Buckshot leaves as its pellets, each dispersed on its own, and the same seed draws them alike.
#[test]
fn every_pellet_flies_dispersed_and_alike_on_the_same_seed() {
  let buckshot: BulletShot = BulletShot {
    pellets: 8,
    dispersion: 0.05,
    ..shot(Vec3::X)
  };
  let fly = || {
    let mut scene: Scene = Scene::new(open_air());

    scene.fire(buckshot.clone()).run(1);
    scene.ballistics.get_bullets().to_vec()
  };
  let pellets: Vec<Bullet> = fly();

  assert_eq!(pellets.len(), 8);
  assert_eq!(pellets, fly());
  assert!(
    pellets
      .windows(2)
      .all(|pair| pair[0].trajectory.start_velocity != pair[1].trajectory.start_velocity)
  );
  assert!(
    pellets
      .iter()
      .all(|pellet| pellet.trajectory.start_velocity.normalize().angle_between(Vec3::X) <= 0.05 + 1e-4)
  );
}
