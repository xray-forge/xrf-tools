use xrf_game_contract::{Shot, ShotAim, WeaponCommand};
use xrf_game_objects::{EntityName, ObjectId};
use xrf_math::glam::Vec3;

use crate::system::weapon_shooter::WeaponShooter;
use crate::tests::fixtures::{BUCK, PUMP, RIFLE};
use crate::tests::scene::Scene;

fn drawn_rifle(rounds: u16, ammo_type: u8) -> (Scene, ObjectId) {
  let mut scene: Scene = Scene::new();
  let rifle: ObjectId = scene.give(RIFLE);

  scene.load(rifle, rounds, ammo_type);
  scene.activate(scene.player, rifle);
  scene.run(0.6);

  (scene, rifle)
}

fn fire_once(scene: &mut Scene) -> Vec<Shot> {
  scene.command(WeaponCommand::FireMode { is_next: true });
  scene.run(0.01);
  scene.command(WeaponCommand::Fire { is_down: true });
  scene.command(WeaponCommand::Fire { is_down: false });
  scene.run(0.2);

  scene.take_shots()
}

// The rifle's hit power is 0.6 and its armour piercing factor 1.5. The armour-piercing round scales hit by 1.1,
// speed by 1.05 and range by 1.2, and pierces at 0.3.
#[test]
fn a_round_leaves_with_the_weapons_ballistics_by_its_factors() {
  let (mut scene, rifle) = drawn_rifle(5, 1);
  let aim: ShotAim = ShotAim {
    origin: Vec3::new(1.0, 1.7, 2.0),
    direction: Vec3::X,
  };

  scene.shooter = WeaponShooter {
    aim,
    ..WeaponShooter::default()
  };
  scene.run(0.01);

  let shots: Vec<Shot> = fire_once(&mut scene);

  assert_eq!(shots.len(), 1, "one round a single-shot pull");

  let shot: &Shot = &shots[0];

  assert_eq!((shot.weapon, shot.shooter), (rifle, scene.player));
  assert_eq!(shot.aim, aim, "it leaves the holder's eye along its view");
  assert_eq!(shot.ammo, EntityName::new("ammo_5_45x39_ap"));
  assert!((shot.power - 0.66).abs() < 1e-6);
  assert!((shot.speed - 945.0).abs() < 1e-3);
  assert!((shot.range - 720.0).abs() < 1e-3);
  assert!((shot.armor_piercing - 0.45).abs() < 1e-6);
  assert_eq!(shot.impulse, 120.0);
  assert_eq!(shot.hit_probability, 0.8);
  assert_eq!(shot.pellets, 1);
  assert!(shot.is_ricochet_allowed);
  let worn: f32 = 0.4 * (1.0 + 2.0 * 0.002);

  assert!(
    (shot.dispersion - (worn + 1.5).to_radians()).abs() < 1e-6,
    "the rifle's 0.5 degrees by the round's 0.8, widened by the shot's own wear, on the player's 1.5"
  );
}

/// Has the player and a new stalker, moving alike, each fire one armour-piercing round of a rifle, and returns their
/// shots in that order.
fn fire_with_a_stalker(scene: &mut Scene) -> [Shot; 2] {
  let stalker: ObjectId = scene.add_holder("stalker");
  let shooter: WeaponShooter = scene.shooter;

  scene.update_holder(stalker, |holder| holder.shooter = shooter);

  for holder in [scene.player, stalker] {
    let rifle: ObjectId = scene.give_to(holder, RIFLE);

    scene.load(rifle, 5, 1);
    scene.activate(holder, rifle);
  }

  scene.run(0.6);

  for holder in [scene.player, stalker] {
    scene.command_holder(holder, WeaponCommand::FireMode { is_next: true });
  }

  scene.run(0.01);

  for holder in [scene.player, stalker] {
    scene.command_holder(holder, WeaponCommand::Fire { is_down: true });
    scene.command_holder(holder, WeaponCommand::Fire { is_down: false });
  }

  scene.run(0.2);

  let shots: [Shot; 2] = scene.take_shots().try_into().expect("one round each");

  assert_eq!(shots.each_ref().map(|shot| shot.shooter), [scene.player, stalker]);

  shots
}

// The rifle's hit power is 0.6, which the armour-piercing round scales by 1.1.
#[test]
fn multiplies_what_the_player_deals_and_no_other_holder() {
  let mut scene: Scene = Scene::new();

  scene.damage_dealt = 0.5;

  let [player, stalker]: [Shot; 2] = fire_with_a_stalker(&mut scene);

  assert!((player.power - 0.33).abs() < 1e-6, "half for the player");
  assert!((stalker.power - 0.66).abs() < 1e-6, "the whole for the stalker");
}

#[test]
fn a_holder_without_a_view_has_no_crosshair_and_the_same_dispersion() {
  let mut scene: Scene = Scene::new();

  scene.shooter.speed = 10.0;

  let [player, stalker]: [Shot; 2] = fire_with_a_stalker(&mut scene);

  assert!(player.dispersion > 0.0);
  assert_eq!(stalker.dispersion, player.dispersion);
  assert!(scene.get_player().dispersion.current > 0.0);
  assert_eq!(scene.get_holder(stalker.shooter).dispersion.current, 0.0);
}

#[test]
fn buckshot_fires_its_pellets_and_a_jam_fires_its_round_then_stops() {
  let mut scene: Scene = Scene::new();
  let pump: ObjectId = scene.give(PUMP);

  scene.load(pump, 2, 0);
  scene.activate(scene.player, pump);
  scene.run(0.6);
  scene.command(WeaponCommand::Fire { is_down: true });
  scene.command(WeaponCommand::Fire { is_down: false });
  scene.run(0.1);

  let shots: Vec<Shot> = scene.take_shots();

  assert_eq!(shots.len(), 1);
  assert_eq!(shots[0].ammo, EntityName::new(BUCK));
  assert_eq!(shots[0].pellets, 8);
  assert!(!shots[0].is_ricochet_allowed);

  let (mut jammed, _) = drawn_rifle(5, 0);

  jammed.jam_every_shot();
  assert_eq!(fire_once(&mut jammed).len(), 1, "a misfired round still leaves");
  assert!(fire_once(&mut jammed).is_empty(), "a jammed weapon fires no more");
}

// Standing still, the player's 0.5 degrees are doubled by the rifle and multiplied by 1.5 for not crouching. The new
// rifle adds its own 0.5. Running at full speed doubles the player's share, which eases in over 2 s a radian.
#[test]
fn dispersion_starts_at_its_target_and_eases_toward_a_new_one() {
  let (mut scene, _) = drawn_rifle(5, 0);
  let still: f32 = 2.0_f32.to_radians();

  assert!((scene.get_player().dispersion.current - still).abs() < 1e-6);

  scene.shooter = WeaponShooter {
    speed: 10.0,
    ..WeaponShooter::default()
  };
  scene.run(0.02);

  let running: f32 = 3.5_f32.to_radians();
  let easing: f32 = scene.get_player().dispersion.current;

  assert!(easing > still && easing < running, "{easing} eases between");

  scene.run(0.1);
  assert!((scene.get_player().dispersion.current - running).abs() < 1e-6);
}

// A quarter turn in one step of 10 ms is about 157 radians a second, measured here as 141 along the chord. It widens
// the player's share fifteen times for that step.
#[test]
fn turning_the_view_widens_the_target_for_the_step_it_turns() {
  let (mut scene, _) = drawn_rifle(5, 0);

  scene.shooter = WeaponShooter {
    aim: ShotAim {
      origin: Vec3::ZERO,
      direction: Vec3::X,
    },
    ..WeaponShooter::default()
  };
  scene.run(0.01);

  let turning: f32 = 0.5_f32.to_radians() + 1.5_f32.to_radians() * (1.0 + 2.0_f32.sqrt() / 0.01 / 10.0);

  assert!((scene.get_player().dispersion.end - turning).abs() < 1e-4);

  scene.run(0.01);
  assert!(
    (scene.get_player().dispersion.end - 2.0_f32.to_radians()).abs() < 1e-6,
    "a still view"
  );
}

// Aiming fixes the player's share to 0.1 degrees. Crouching without moving fast applies both crouch factors and drops
// the widening for moving fast.
#[test]
fn aiming_and_crouching_narrow_the_players_share() {
  let (mut scene, _) = drawn_rifle(5, 0);
  let weapon: f32 = 0.5_f32.to_radians();

  scene.shooter = WeaponShooter {
    is_crouched: true,
    ..WeaponShooter::default()
  };
  scene.run(1.0);

  let crouched: f32 = 1.0_f32.to_radians() * 0.75 * 0.5;

  assert!((scene.get_player().dispersion.current - (weapon + crouched)).abs() < 1e-6);

  scene.command(WeaponCommand::Aim { is_down: true });
  scene.run(1.0);
  assert!((scene.get_player().dispersion.current - (weapon + 0.1_f32.to_radians())).abs() < 1e-6);
}

#[test]
fn a_type_the_weapon_does_not_take_fires_as_its_first() {
  let (mut scene, _) = drawn_rifle(5, 9);

  assert_eq!(fire_once(&mut scene)[0].ammo, EntityName::new("ammo_5_45x39_fmj"));
}
