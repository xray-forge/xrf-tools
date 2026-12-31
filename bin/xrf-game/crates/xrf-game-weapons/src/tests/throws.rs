//! Weapons that are thrown from the hand: grenades, which are used up, and bolts, which never run out.

use xrf_game_contract::{ProjectileLaunch, WeaponCommand};
use xrf_game_objects::{ObjectCreature, ObjectId};

use crate::event::weapon_event_kind::WeaponEventKind;
use crate::state::weapon_state::WeaponState;
use crate::tests::fixtures::{BOLT, F1, RIFLE};
use crate::tests::scene::Scene;

/// Creates a scene whose player holds a drawn `entity`.
fn drawn(entity: &str) -> (Scene, ObjectId) {
  let mut scene: Scene = Scene::new();
  let item: ObjectId = scene.give(entity);

  scene.activate(scene.player, item);
  scene.run(0.6);
  assert_eq!(scene.get_hand().state, WeaponState::Idle);
  scene.take_sounds();

  (scene, item)
}

fn is_held(scene: &Scene, item: ObjectId) -> bool {
  scene.objects.get_parent(item) == Some(scene.player)
}

fn list_speeds(scene: &mut Scene) -> Vec<f32> {
  scene.take_launches().iter().map(|launch| launch.speed).collect()
}

#[test]
fn the_trigger_pulls_the_pin_and_throws_the_grenade_at_the_mark_of_its_motion() {
  let (mut scene, grenade) = drawn(F1);

  scene.command(WeaponCommand::Fire { is_down: true });
  scene.command(WeaponCommand::Fire { is_down: false });
  scene.run(0.2);
  assert_eq!(scene.get_hand().state, WeaponState::ThrowStart);
  assert_eq!(scene.take_sounds(), ["f1_pin"]);

  scene.run(0.2);
  assert_eq!(scene.get_hand().state, WeaponState::Throw);
  assert!(scene.take_launches().is_empty(), "the mark is still ahead");
  assert!(is_held(&scene, grenade));

  scene.run(0.2);

  let launches: Vec<ProjectileLaunch> = scene.take_launches();

  assert_eq!(launches.len(), 1);
  assert_eq!((launches[0].weapon, launches[0].speed), (None, 25.0));
  assert_eq!(launches[0].projectile.as_str(), F1);
  assert!(!is_held(&scene, grenade), "it is used up");

  scene.forget_released();
  assert!(scene.get_hand().has_thrown(), "the motion plays on");

  scene.run(0.5);
  assert!(scene.get_player().hand.is_none(), "nothing is left to hold");
  assert!(scene.take_launches().is_empty(), "it left once");
}

#[test]
fn a_throw_held_back_leaves_on_release_at_a_speed_that_grew_to_its_full() {
  for (held, least, most) in [(0.0, 10.0, 10.0), (0.8, 18.0, 22.0), (3.0, 30.0, 30.0)] {
    let (mut scene, _) = drawn(F1);

    scene.command(WeaponCommand::Aim { is_down: true });
    scene.run(held);
    scene.command(WeaponCommand::Aim { is_down: false });
    scene.run(0.7);

    let speeds: Vec<f32> = list_speeds(&mut scene);

    assert_eq!(speeds.len(), 1, "held {held}");
    assert!((least..=most).contains(&speeds[0]), "held {held}: {speeds:?}");
  }
}

#[test]
fn a_release_of_everything_puts_the_pin_back_and_the_grenade_stays() {
  for held in [0.1, 1.0] {
    let (mut scene, grenade) = drawn(F1);

    scene.command(WeaponCommand::Aim { is_down: true });
    scene.run(held);
    scene.command(WeaponCommand::ReleaseAll);
    scene.run(1.0);

    assert_eq!(scene.get_hand().state, WeaponState::Idle);
    assert_eq!(scene.get_hand().throw, None);
    assert!(is_held(&scene, grenade) && scene.take_launches().is_empty());

    scene.command(WeaponCommand::Fire { is_down: true });
    scene.run(1.0);
    assert_eq!(list_speeds(&mut scene), [25.0], "it is thrown afterwards");
  }
}

#[test]
fn a_bolt_without_motions_leaves_at_once_never_runs_out_and_is_not_held_back() {
  let (mut scene, bolt) = drawn(BOLT);

  scene.command(WeaponCommand::Aim { is_down: true });
  scene.run(0.1);
  assert_eq!(scene.get_hand().state, WeaponState::Idle, "it has no charge");

  for _ in 0..2 {
    scene.command(WeaponCommand::Fire { is_down: true });
    scene.run(0.05);
    assert_eq!(list_speeds(&mut scene), [20.0]);
    assert!(is_held(&scene, bolt));
    assert_eq!(scene.get_hand().state, WeaponState::Showing, "it is drawn again");
    scene.run(0.6);
  }
}

#[test]
fn another_weapon_taken_puts_a_readied_grenade_away_and_one_being_thrown_flies() {
  let (mut scene, grenade) = drawn(F1);
  let rifle: ObjectId = scene.give(RIFLE);

  scene.command(WeaponCommand::Aim { is_down: true });
  scene.run(1.0);
  scene.activate(scene.player, rifle);
  scene.run(1.0);
  assert_eq!(scene.get_hand().item, rifle);
  assert!(is_held(&scene, grenade) && scene.take_launches().is_empty());

  scene.activate(scene.player, grenade);
  scene.run(1.1);
  scene.command(WeaponCommand::Fire { is_down: true });
  scene.run(0.4);
  assert_eq!(scene.get_hand().state, WeaponState::Throw);
  scene.activate(scene.player, rifle);
  scene.run(0.3);
  assert_eq!(list_speeds(&mut scene), [25.0]);
  scene.run(1.0);
  assert_eq!(scene.get_hand().item, rifle);
}

#[test]
fn a_holder_that_dies_with_the_pin_out_drops_the_grenade_live() {
  for (held, speeds) in [(0.0, vec![]), (1.0, vec![0.0])] {
    let (mut scene, grenade) = drawn(F1);

    if held > 0.0 {
      scene.command(WeaponCommand::Aim { is_down: true });
      scene.run(held);
    }

    scene.objects.set_creature(scene.player, ObjectCreature { health: 0.0 });
    scene.run(0.1);

    assert_eq!(list_speeds(&mut scene), speeds);
    assert_eq!(
      is_held(&scene, grenade),
      speeds.is_empty(),
      "one at rest stays with the body"
    );
    assert_eq!(
      scene.count_events(|kind| *kind == WeaponEventKind::ThrowStart),
      speeds.len()
    );
  }
}

#[test]
fn a_grenade_taken_from_the_hand_before_it_leaves_is_not_thrown() {
  let (mut scene, grenade) = drawn(F1);

  scene.command(WeaponCommand::Fire { is_down: true });
  scene.run(0.4);
  assert_eq!(scene.get_hand().state, WeaponState::Throw);
  scene.objects.transfer(grenade, None, 1);
  scene.run(1.0);

  assert!(scene.get_player().hand.is_none() && scene.take_launches().is_empty());
}
