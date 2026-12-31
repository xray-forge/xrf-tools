//! Rounds that launch a projectile in place of bullets.

use xrf_game_contract::{ProjectileLaunch, ShotAim, WeaponCommand};
use xrf_game_objects::{EntityName, ObjectId};
use xrf_math::glam::Vec3;

use crate::system::weapon_shooter::WeaponShooter;
use crate::tests::fixtures::{GRENADE, LAUNCHER};
use crate::tests::scene::Scene;

fn pull(scene: &mut Scene) -> Vec<ProjectileLaunch> {
  scene.command(WeaponCommand::Fire { is_down: true });
  scene.command(WeaponCommand::Fire { is_down: false });
  scene.run(0.6);

  scene.take_launches()
}

#[test]
fn a_launchers_round_leaves_along_the_aim_as_its_projectile_and_fires_no_bullet() {
  let mut scene: Scene = Scene::new();
  let launcher: ObjectId = scene.give(LAUNCHER);
  let aim: ShotAim = ShotAim {
    origin: Vec3::new(1.0, 1.7, 2.0),
    direction: Vec3::X,
  };
  let launch: ProjectileLaunch = ProjectileLaunch {
    shooter: scene.player,
    weapon: Some(launcher),
    projectile: EntityName::new(GRENADE),
    aim,
    speed: 32.0,
    is_drop_compensated: false,
  };

  scene.load(launcher, 2, 0);
  scene.activate(scene.player, launcher);
  scene.shooter = WeaponShooter {
    aim,
    ..WeaponShooter::default()
  };
  scene.run(0.6);

  assert_eq!(
    pull(&mut scene),
    std::slice::from_ref(&launch),
    "no dispersion turns it"
  );
  assert_eq!(scene.get_rounds(launcher), 1);

  scene.command(WeaponCommand::Aim { is_down: true });
  assert_eq!(
    pull(&mut scene),
    [ProjectileLaunch {
      is_drop_compensated: true,
      ..launch
    }],
    "its drop is made up for while it is aimed"
  );
  assert_eq!(pull(&mut scene), [], "it is empty");
  assert_eq!(scene.take_shots(), []);
}
