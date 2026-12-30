use xrf_game_contract::WeaponCommand;
use xrf_game_objects::{EntityName, ObjectId};

use crate::definition::weapon_sight::WeaponSight;
use crate::definition::weapon_sight_zoom::WeaponSightZoom;
use crate::state::weapon_zoom::WeaponZoom;
use crate::system::weapons::Weapons;
use crate::tests::fixtures::{DEFINITIONS, RIFLE, SCOPE, SHOTGUN, SUPPRESSOR, read_definitions};
use crate::tests::scene::Scene;

fn find_magnification(scene: &Scene, weapon: &str, fitted: &[ObjectId]) -> Option<(Option<ObjectId>, f32)> {
  Weapons::find_sight(
    &scene.configs,
    scene.configs.get(&EntityName::new(weapon)).expect("a weapon"),
    &scene.objects,
    fitted,
  )
  .map(|(item, sight)| (item, sight.magnification))
}

#[test]
fn a_fitted_scope_s_sight_replaces_the_weapon_s_own() {
  let mut scene: Scene = Scene::new();
  let rifle: ObjectId = scene.give(RIFLE);
  let suppressor: ObjectId = scene.fit(rifle, SUPPRESSOR);
  let scope: ObjectId = scene.fit(rifle, SCOPE);

  assert_eq!(find_magnification(&scene, RIFLE, &[]), Some((None, 1.5)));
  assert_eq!(
    find_magnification(&scene, RIFLE, &[suppressor]),
    Some((None, 1.5)),
    "what has no sight leaves the weapon's"
  );
  assert_eq!(
    find_magnification(&scene, RIFLE, &[suppressor, scope]),
    Some((Some(scope), 8.0))
  );
  assert_eq!(
    find_magnification(&scene, SHOTGUN, &[scope]),
    None,
    "a weapon that takes no aim has no sight"
  );
}

#[test]
fn each_zoom_step_changes_the_size_by_the_same_share() {
  let sight: WeaponSight = WeaponSight {
    magnification: 8.0,
    zoom: Some(WeaponSightZoom {
      least_magnification: 1.0,
      steps: 3,
    }),
  };

  for (steps_out, magnification) in [(0, 8.0), (1, 4.0), (2, 2.0), (3, 1.0), (9, 1.0)] {
    assert!((sight.get_magnification(steps_out) - magnification).abs() < 1e-5);
  }

  assert_eq!(WeaponSight { zoom: None, ..sight }.get_magnification(2), 8.0);
}

#[test]
fn zooms_only_the_sight_aimed_through_between_its_ends() {
  let mut scene: Scene = Scene::new();
  let rifle: ObjectId = scene.give(RIFLE);
  let zoom = |scene: &mut Scene, is_in: bool| -> u8 {
    scene.command(WeaponCommand::Zoom { is_in });
    scene.run(0.01);

    scene.get_hand().zoom.steps_out
  };

  scene.activate(scene.player, rifle);
  scene.run(0.6);
  scene.command(WeaponCommand::Aim { is_down: true });
  scene.run(0.1);
  assert_eq!(zoom(&mut scene, false), 0, "the weapon's own sight is fixed");

  let scope: ObjectId = scene.fit(rifle, SCOPE);

  assert_eq!(
    [false, false, false, true, true, true].map(|is_in| zoom(&mut scene, is_in)),
    [1, 2, 2, 1, 0, 0]
  );

  zoom(&mut scene, false);
  scene.command(WeaponCommand::Aim { is_down: false });
  scene.run(0.1);
  assert_eq!(zoom(&mut scene, false), 1, "lowered, it keeps its step");

  scene.objects.transfer(scope, None, 0);
  scene.command(WeaponCommand::Aim { is_down: true });
  scene.run(0.1);

  let other: ObjectId = scene.fit(rifle, SCOPE);
  let set: WeaponZoom = scene.get_hand().zoom;

  assert_eq!(
    [Some(scope), Some(other), None].map(|item| set.get_steps_out(item)),
    [1, 0, 0],
    "another sight comes zoomed in"
  );
  assert_eq!(zoom(&mut scene, false), 1);
  scene.objects.transfer(other, None, 0);
  assert_eq!(zoom(&mut scene, false), 0, "a fixed sight has no steps");
}

#[test]
fn refuses_a_zoom_out_to_no_less_than_the_most() {
  let failures: Vec<String> = read_definitions(&DEFINITIONS.replace(
    "sight.zoom.least_magnification = 2",
    "sight.zoom.least_magnification = 8",
  ))
  .1;

  assert_eq!(failures.len(), 1);
  assert!(
    failures[0].contains("sight.zoom.least_magnification") && failures[0].contains("is not below the magnification, 8"),
    "{failures:?}"
  );
}
