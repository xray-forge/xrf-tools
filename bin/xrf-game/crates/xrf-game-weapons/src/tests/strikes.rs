//! Weapons that strike: a knife's two attacks and a bayonet, when they land and what they may be broken off by.

use xrf_game_contract::{SoundKind, Strike, WeaponCommand};
use xrf_game_objects::ObjectId;

use crate::event::weapon_event_kind::WeaponEventKind;
use crate::hud::weapon_action::WeaponAction;
use crate::state::weapon_attack::WeaponAttack;
use crate::state::weapon_state::WeaponState;
use crate::tests::fixtures::{BAYONET, DEFINITIONS, KNIFE, RIFLE, configs_of};
use crate::tests::scene::Scene;

const PULL: WeaponCommand = WeaponCommand::Fire { is_down: true };

const STAB: WeaponCommand = WeaponCommand::Aim { is_down: true };

/// Creates a scene whose player holds a drawn knife.
fn drawn() -> (Scene, ObjectId) {
  let mut scene: Scene = Scene::new();
  let knife: ObjectId = scene.give(KNIFE);

  scene.activate(scene.player, knife);
  scene.run(0.6);
  assert_eq!(scene.get_hand().state, WeaponState::Idle);
  scene.take_sounds();

  (scene, knife)
}

fn list_powers(scene: &mut Scene) -> Vec<f32> {
  scene.take_strikes().iter().map(|strike| strike.hit.power).collect()
}

fn get_action(scene: &Scene) -> Option<WeaponAction> {
  scene.get_hand().motion.as_ref().map(|motion| motion.action)
}

#[test]
fn the_trigger_strikes_once_at_the_mark_of_its_motion_and_draws_the_knife_back() {
  let (mut scene, knife) = drawn();

  scene.command(PULL);
  scene.run(0.05);
  assert_eq!(get_action(&scene), Some(WeaponAction::Strike));
  assert!(scene.take_strikes().is_empty(), "the mark is still ahead");

  scene.run(0.1);

  let strikes: Vec<Strike> = scene.take_strikes();
  let [strike] = &strikes[..] else {
    panic!("one strike, not {strikes:?}");
  };

  assert_eq!((strike.striker, strike.weapon), (scene.player, knife));
  assert_eq!(strike.aim, scene.shooter.aim);
  assert_eq!((strike.hit.power, strike.hit.impulse), (1.0, 10.0));
  assert_eq!((strike.reach.distance, strike.max_targets), (1.7, 3));
  assert_eq!(strike.next_target_share, 0.75);
  assert_eq!(scene.take_sound_kinds(), [SoundKind::WeaponStrike]);
  assert_eq!(scene.get_hand().state, WeaponState::Strike, "the motion plays on");

  scene.run(0.3);
  assert_eq!(get_action(&scene), Some(WeaponAction::StrikeEnd));
  scene.run(1.0);
  assert_eq!(scene.get_hand().state, WeaponState::Idle);
  assert!(scene.take_strikes().is_empty(), "a trigger held strikes once");
}

#[test]
fn the_aim_and_the_switch_make_the_second_strike_which_lands_as_its_motion_without_a_mark_ends() {
  let (mut scene, _) = drawn();

  for command in [STAB, WeaponCommand::SwitchAttack] {
    scene.command(command);
    scene.run(0.2);
    assert_eq!(get_action(&scene), Some(WeaponAction::SecondaryStrike));
    assert!(!scene.get_hand().is_aiming);
    assert!(scene.take_strikes().is_empty());

    scene.run(0.15);
    assert_eq!(list_powers(&mut scene), [3.0]);
    assert_eq!(
      scene.get_hand().state,
      WeaponState::Idle,
      "no motion draws the knife back"
    );
    assert_eq!(scene.get_hand().attack, WeaponAttack::Primary);
  }

  scene.command(PULL);
  scene.run(0.2);
  assert_eq!(list_powers(&mut scene), [1.0], "the trigger still slashes");
}

#[test]
fn a_strike_under_way_takes_no_other_and_one_that_has_not_landed_is_taken_back() {
  let (mut scene, _) = drawn();

  scene.command(PULL);
  scene.run(0.05);
  scene.command(STAB);
  scene.command(PULL);
  scene.run(1.0);
  assert_eq!(list_powers(&mut scene), [1.0]);

  scene.command(PULL);
  scene.run(0.05);
  scene.command(WeaponCommand::ReleaseAll);
  scene.run(0.02);
  assert_eq!(scene.get_hand().state, WeaponState::Idle);
  scene.run(1.0);
  assert!(scene.take_strikes().is_empty(), "it hits nobody");

  scene.command(PULL);
  scene.run(0.2);
  scene.command(WeaponCommand::ReleaseAll);
  scene.run(0.02);
  assert_eq!(list_powers(&mut scene), [1.0]);
  assert_eq!(scene.get_hand().state, WeaponState::Strike, "one that landed plays on");
}

#[test]
fn another_weapon_taken_before_a_strike_lands_leaves_it_out() {
  let (mut scene, _) = drawn();
  let rifle: ObjectId = scene.give(RIFLE);

  scene.command(PULL);
  scene.run(0.05);
  scene.activate(scene.player, rifle);
  scene.run(1.5);
  assert_eq!(scene.get_hand().item, rifle);
  assert!(scene.take_strikes().is_empty());
}

#[test]
fn a_knife_without_a_holster_motion_is_put_away_at_once_even_as_it_strikes() {
  for is_striking in [false, true] {
    let (mut scene, _) = drawn();
    let rifle: ObjectId = scene.give(RIFLE);

    scene.configs = configs_of(&DEFINITIONS.replace("motions.holster.motion = hand_hide\n", ""));

    if is_striking {
      scene.command(PULL);
      scene.run(0.05);
    }

    scene.activate(scene.player, rifle);
    scene.run(0.05);
    assert_eq!(scene.get_hand().item, rifle, "striking: {is_striking}");
    assert!(scene.take_strikes().is_empty());
  }
}

#[test]
fn what_a_holder_deals_multiplies_the_power_and_not_the_push() {
  let (mut scene, _) = drawn();

  scene.damage_dealt = 1.5;
  scene.command(PULL);
  scene.run(0.2);

  let strikes: Vec<Strike> = scene.take_strikes();

  assert_eq!(strikes.len(), 1);
  assert_eq!((strikes[0].hit.power, strikes[0].hit.impulse), (1.5, 10.0));
}

#[test]
fn a_bayonet_stabs_by_the_switch_from_a_rifle_that_keeps_its_own_attack_and_sights() {
  let mut scene: Scene = Scene::new();
  let rifle: ObjectId = scene.give(RIFLE);
  let bayonet: ObjectId = scene.fit(rifle, BAYONET);

  scene.load(rifle, 30, 0);
  scene.activate(scene.player, rifle);
  scene.run(1.0);
  scene.command(STAB);
  scene.run(0.5);
  assert!(scene.get_hand().is_aiming, "the aim control raises the sights of a gun");
  assert!(scene.take_strikes().is_empty());

  scene.command(WeaponCommand::SwitchAttack);
  scene.run(0.1);
  assert_eq!(get_action(&scene), Some(WeaponAction::SecondaryStrike));
  assert!(!scene.get_hand().is_aiming, "the sights are lowered");
  scene.run(0.4);

  let strikes: Vec<Strike> = scene.take_strikes();

  assert_eq!(strikes.len(), 1);
  assert_eq!((strikes[0].weapon, strikes[0].hit.power), (bayonet, 2.0));
  assert_eq!(scene.get_hand().attack, WeaponAttack::Primary);
  assert_eq!(
    scene.count_events(|kind| matches!(kind, WeaponEventKind::SwitchAttack)),
    0
  );
  assert_eq!(scene.count_events(|kind| matches!(kind, WeaponEventKind::Strike)), 1);

  scene.command(PULL);
  scene.run(0.1);
  assert!(!scene.take_shots().is_empty(), "the trigger still fires");
}

#[test]
fn a_bayonet_taken_off_before_its_stab_lands_hits_nobody() {
  let mut scene: Scene = Scene::new();
  let rifle: ObjectId = scene.give(RIFLE);
  let bayonet: ObjectId = scene.fit(rifle, BAYONET);

  scene.activate(scene.player, rifle);
  scene.run(1.0);
  scene.command(WeaponCommand::SwitchAttack);
  scene.run(0.05);
  assert_eq!(scene.get_hand().state, WeaponState::Strike);

  scene.objects.transfer(bayonet, Some(scene.player), 0);
  scene.run(0.02);
  assert_eq!(
    (scene.get_hand().state, scene.get_hand().strike),
    (WeaponState::Idle, None)
  );
  scene.run(1.0);
  assert!(scene.take_strikes().is_empty());
}
