use xrf_game_contract::ViewState;
use xrf_game_inventory::InventoryConfig;
use xrf_game_objects::ObjectId;
use xrf_random::{RandomAddress, RandomStream};

use crate::config::camera_recoil::CameraRecoil;
use crate::state::weapon_command::WeaponCommand;
use crate::state::weapon_recoil::WeaponRecoil;
use crate::tests::fixtures::{PUMP, RIFLE, configs};
use crate::tests::scene::Scene;

/// A scene whose actor holds the rifle drawn with 10 rounds of ammo type `ammo_type`, turned to its single-shot mode.
fn drawn_rifle(ammo_type: u8) -> Scene {
  let mut scene: Scene = Scene::new();
  let rifle: ObjectId = scene.give(RIFLE);

  scene.load(rifle, (10, ammo_type));
  scene.run(0.6);
  scene.command(WeaponCommand::FireMode { is_next: true });
  scene.run(0.3);
  scene.take_kicks();

  scene
}

/// Holds the trigger of `scene`'s weapon for `seconds` and answers the kicks.
fn fire(scene: &mut Scene, seconds: f32) -> Vec<ViewState> {
  scene.command(WeaponCommand::Fire { is_down: true });
  scene.run(seconds);
  scene.command(WeaponCommand::Fire { is_down: false });
  scene.run(0.2);

  scene.take_kicks()
}

/// The kicks' pitch in degrees, a climb negative.
fn get_pitches(kicks: &[ViewState]) -> Vec<f32> {
  kicks.iter().map(|kick| kick.pitch.to_degrees()).collect()
}

fn is_near(a: f32, b: f32) -> bool {
  (a - b).abs() < 1e-4
}

// The rifle climbs 0.5 degrees a shot, all of it taken, and 0.1 more for each shot of a pull before it; its swing draws
// within the share of its 2 degrees climbed times its 1 degree step.
#[test]
fn a_single_shot_climbs_the_view_once_and_holds_where_it_climbed() {
  let mut scene: Scene = drawn_rifle(0);
  let kicks: Vec<ViewState> = fire(&mut scene, 0.05);

  assert_eq!(kicks.len(), 1, "one turn for the one shot, none after");
  assert!(is_near(kicks[0].pitch.to_degrees(), -0.5));
  assert!(kicks[0].yaw.to_degrees().abs() <= 0.25);
  assert!(
    is_near(scene.get_view().pitch, kicks[0].pitch),
    "the player's view holds the climb"
  );
  assert!(
    scene.get_player().recoil.is_some_and(|recoil| recoil.is_active),
    "a single-shot recoil that never returns stays"
  );
}

// A burst's climb adds up until its 2 degrees cap, where a draw keeps it within 4%, and lasts until the pull stops.
#[test]
fn an_automatic_pull_climbs_more_each_shot_to_the_cap_and_never_returns() {
  let mut scene: Scene = drawn_rifle(0);

  scene.command(WeaponCommand::FireMode { is_next: true });
  scene.command(WeaponCommand::FireMode { is_next: true });
  scene.run(0.6);

  let pitches: Vec<f32> = get_pitches(&fire(&mut scene, 0.35));

  assert_eq!(pitches.len(), 4, "four shots at 600 a minute: {pitches:?}");

  for (pitch, expected) in pitches.iter().zip([-0.5, -0.6, -0.7]) {
    assert!(is_near(*pitch, expected), "{pitches:?}");
  }

  // The fourth shot's 0.8 passes the cap from the 1.8 climbed.
  let climbed: f32 = pitches.iter().sum();

  assert!((-2.08..=-1.92).contains(&climbed), "climbed {climbed}: {pitches:?}");
  assert_eq!(scene.get_player().recoil, None, "the recoil ends with the pull");
}

#[test]
fn an_automatic_recoil_lasts_while_the_trigger_is_held() {
  let mut scene: Scene = drawn_rifle(0);

  scene.command(WeaponCommand::FireMode { is_next: true });
  scene.command(WeaponCommand::FireMode { is_next: true });
  scene.run(0.6);
  scene.command(WeaponCommand::Fire { is_down: true });
  scene.run(0.15);

  let recoil: WeaponRecoil = scene.get_player().recoil.expect("a recoil between shots of a burst");

  assert!(is_near(recoil.vertical.to_degrees(), 1.1), "{recoil:?}");
}

// The armour-piercing round climbs twice the rifle's dispersion; aiming climbs by the 0.25 degrees
// `zoom_cam_dispersion` gives in place of the hip's 0.5.
#[test]
fn the_round_and_the_sights_scale_the_climb() {
  let mut scene: Scene = drawn_rifle(1);

  assert!(is_near(get_pitches(&fire(&mut scene, 0.05))[0], -1.0));

  let mut scene: Scene = drawn_rifle(0);

  scene.command(WeaponCommand::Aim { is_down: true });
  scene.run(1.0);
  scene.take_kicks();
  assert!(is_near(get_pitches(&fire(&mut scene, 0.05))[0], -0.25));
}

#[test]
fn hiding_the_weapon_stops_its_recoil() {
  let mut scene: Scene = drawn_rifle(0);

  fire(&mut scene, 0.05);
  assert!(scene.get_player().recoil.is_some());

  scene.give(PUMP);
  scene
    .inventory
    .edit(0)
    .activate(&scene.objects, scene.player, InventoryConfig::PISTOL_SLOT)
    .expect("activated");
  scene.run(0.01);
  assert_eq!(scene.get_player().recoil, None);
}

// A returning recoil relaxes at 10 degrees a second from the step it climbs, its swing reaching centre with it, so the
// turns sum to nothing once it ends.
#[test]
fn a_returning_recoil_relaxes_back_to_where_it_began() {
  let config: CameraRecoil = CameraRecoil {
    is_returning: true,
    ..configs().get(RIFLE).expect("read").recoil
  };
  let mut recoil: WeaponRecoil = WeaponRecoil::new(ObjectId::of_index(1), config);
  let mut stream: RandomStream = RandomStream::new(7, RandomAddress::default());

  recoil.shot((1, 1.0, false), &mut stream);

  let first: (f32, f32) = recoil.update(0.01);

  assert!(
    is_near(first.0.to_degrees(), 0.4),
    "climbed 0.5, relaxed 0.1: {first:?}"
  );

  let mut total: (f32, f32) = first;

  while recoil.is_active {
    let (vertical, horizontal): (f32, f32) = recoil.update(0.01);

    assert!(vertical <= 0.0);
    total = (total.0 + vertical, total.1 + horizontal);
  }

  assert!(total.0.abs() < 1e-6 && total.1.abs() < 1e-4, "{total:?}");
}
