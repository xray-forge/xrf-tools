use xrf_game_contract::WeaponCommand;
use xrf_game_objects::{ObjectAmmo, ObjectCreature, ObjectId, ObjectTrader};

use crate::event::weapon_event_kind::WeaponEventKind;
use crate::state::weapon_state::WeaponState;
use crate::tests::fixtures::{AP, BUCK, FMJ, PUMP, RIFLE};
use crate::tests::scene::Scene;

/// A scene whose actor holds the rifle drawn with `rounds` of its first ammo.
fn drawn_rifle(rounds: u16) -> (Scene, ObjectId) {
  let mut scene: Scene = Scene::new();
  let rifle: ObjectId = scene.give(RIFLE);

  scene.load(rifle, (rounds, 0));
  scene.activate(scene.player, rifle);
  scene.run(0.6);

  (scene, rifle)
}

#[test]
fn a_weapon_taken_in_hand_shows_through_its_draw_then_idles() {
  let mut scene: Scene = Scene::new();
  let rifle: ObjectId = scene.give(RIFLE);

  scene.activate(scene.player, rifle);
  scene.run(0.01);

  assert_eq!(scene.get_hand().item, rifle);
  assert_eq!(scene.get_hand().state, WeaponState::Showing);
  assert!(scene.get_hand().is_pending, "a drawing weapon takes no command");

  scene.run(0.4);
  assert_eq!(scene.get_hand().state, WeaponState::Showing, "the draw lasts 500 ms");

  scene.run(0.2);
  assert_eq!(scene.get_hand().state, WeaponState::Idle);
  assert!(!scene.get_hand().is_pending);
  assert_eq!(scene.count_events(|kind| *kind == WeaponEventKind::Show), 1);
}

#[test]
fn automatic_fire_spends_a_round_each_shot_time_until_let_go() {
  let (mut scene, rifle) = drawn_rifle(30);

  scene.command(WeaponCommand::Fire { is_down: true });
  scene.run(0.5);
  scene.command(WeaponCommand::Fire { is_down: false });
  scene.run(0.3);

  let (rounds, _) = scene.get_rounds(rifle);
  let spent: usize = usize::from(30 - rounds);

  assert!(
    (5..=6).contains(&spent),
    "about one shot in each 100 ms held, {spent} spent"
  );
  assert_eq!(
    scene.count_events(|kind| matches!(kind, WeaponEventKind::Shot { .. })),
    spent
  );
  assert_eq!(scene.get_hand().state, WeaponState::Idle);

  let condition: f32 = scene.objects.get_items().get(rifle).expect("an item").condition;

  assert!(
    (condition - (1.0 - 0.001 * spent as f32)).abs() < 1e-5,
    "each shot wears 0.001"
  );
}

#[test]
fn a_single_shot_mode_fires_once_a_pull_and_a_burst_its_count() {
  let (mut scene, rifle) = drawn_rifle(30);

  scene.command(WeaponCommand::FireMode { is_next: true });
  scene.run(0.01);
  assert_eq!(
    scene.get_item(rifle).map(|it| it.fire_mode),
    Some(0),
    "from automatic around to single"
  );

  scene.command(WeaponCommand::Fire { is_down: true });
  scene.run(0.5);
  scene.command(WeaponCommand::Fire { is_down: false });
  scene.run(0.1);
  assert_eq!(scene.get_rounds(rifle).0, 29);

  scene.command(WeaponCommand::FireMode { is_next: true });
  scene.command(WeaponCommand::Fire { is_down: true });
  scene.run(0.5);
  scene.command(WeaponCommand::Fire { is_down: false });
  scene.run(0.1);
  assert_eq!(scene.get_rounds(rifle).0, 26, "a burst of three");
}

#[test]
fn a_reload_fills_from_the_boxes_in_order_and_throws_an_emptied_one_away() {
  let (mut scene, rifle) = drawn_rifle(25);
  let first: ObjectId = scene.give(FMJ);

  scene.give(FMJ);
  scene.objects.set_ammo(first, ObjectAmmo { rounds: 3 });
  scene.command(WeaponCommand::Reload);
  scene.run(0.01);

  assert_eq!(scene.get_hand().state, WeaponState::Reload);
  assert!(scene.get_hand().is_pending);
  assert_eq!(
    scene.get_rounds(rifle).0,
    25,
    "the magazine fills at the motion's mark, not at once"
  );

  scene.run(1.5);

  assert_eq!(scene.get_hand().state, WeaponState::Idle);
  assert_eq!(scene.get_rounds(rifle), (30, 0));
  assert_eq!(scene.list_boxes(FMJ), [28]);
  assert!(!scene.objects.get_records().contains(first), "the emptied box is gone");
  assert_eq!(
    scene.count_events(|kind| matches!(kind, WeaponEventKind::Reload { is_empty: false, .. })),
    1
  );
}

#[test]
fn a_full_magazine_or_no_box_of_its_type_does_not_reload() {
  let (mut full, _) = drawn_rifle(30);

  full.give(FMJ);
  full.command(WeaponCommand::Reload);
  full.run(0.1);
  assert_eq!(full.get_hand().state, WeaponState::Idle, "a full magazine");

  let (mut other, rifle) = drawn_rifle(12);

  other.give(AP);
  other.command(WeaponCommand::Reload);
  other.run(0.1);
  assert_eq!(
    other.get_hand().state,
    WeaponState::Idle,
    "rounds loaded keep their type"
  );
  assert_eq!(other.get_rounds(rifle), (12, 0));
}

/// Makes the actor a holder whose trader row loads from nothing, as a stalker's does, at `health`.
fn make_unlimited(scene: &mut Scene, health: f32) {
  let player: ObjectId = scene.player;

  scene.objects.set_creature(player, ObjectCreature { health });
  scene.objects.set_trader(
    player,
    ObjectTrader {
      profile: String::from("stalker"),
      character: None,
      rank: None,
      reputation: None,
      is_infinite_ammo: true,
    },
  );
}

#[test]
fn an_unlimited_holder_reloads_full_from_nothing_and_its_box_takes_back_what_was_loaded() {
  let (mut scene, rifle) = drawn_rifle(12);
  let carried: ObjectId = scene.give(FMJ);

  make_unlimited(&mut scene, 1.0);
  scene.objects.set_ammo(carried, ObjectAmmo { rounds: 25 });
  scene.command(WeaponCommand::Reload);
  scene.run(1.6);

  assert_eq!(scene.get_hand().state, WeaponState::Idle);
  assert_eq!(scene.get_rounds(rifle), (30, 0));
  // The box fills with what was loaded, the rest gone rather than boxed, as `UnloadMagazine` spawns none.
  assert_eq!(scene.list_boxes(FMJ), [30]);

  let (mut empty, rifle) = drawn_rifle(0);

  make_unlimited(&mut empty, 1.0);
  empty.command(WeaponCommand::Reload);
  empty.run(1.6);
  assert_eq!(empty.get_rounds(rifle), (30, 0), "no box carried at all");
}

#[test]
fn a_dead_holder_or_a_round_that_may_not_be_unlimited_loads_only_from_boxes() {
  let (mut dead, rifle) = drawn_rifle(12);

  make_unlimited(&mut dead, 0.0);
  dead.command(WeaponCommand::Reload);
  dead.run(1.6);
  assert_eq!(dead.get_rounds(rifle), (12, 0), "the dead are not unlimited");

  let mut scene: Scene = Scene::new();
  let pump: ObjectId = scene.give(PUMP);

  make_unlimited(&mut scene, 1.0);
  scene.activate(scene.player, pump);
  scene.run(0.6);
  scene.command(WeaponCommand::Reload);
  scene.run(3.0);
  assert_eq!(scene.get_rounds(pump), (0, 0), "buckshot says it can not be unlimited");
}

#[test]
fn the_next_ammo_type_unloads_the_loaded_rounds_into_a_new_box() {
  let (mut scene, rifle) = drawn_rifle(12);

  scene.give(AP);
  scene.command(WeaponCommand::NextAmmoType);
  scene.run(1.6);

  assert_eq!(scene.get_hand().state, WeaponState::Idle);
  assert_eq!(scene.get_rounds(rifle), (30, 1));
  assert_eq!(scene.list_boxes(FMJ), [12], "the unloaded rounds in a box of their own");
  assert!(scene.list_boxes(AP).is_empty());
}

#[test]
fn a_jammed_weapon_clicks_until_a_reload_clears_it() {
  let (mut scene, rifle) = drawn_rifle(10);

  scene.give(FMJ);
  scene.jam_every_shot();
  scene.command(WeaponCommand::Fire { is_down: true });
  scene.run(0.5);
  scene.command(WeaponCommand::Fire { is_down: false });

  assert_eq!(scene.get_rounds(rifle).0, 9, "the jamming round is spent");
  assert_eq!(scene.get_item(rifle).map(|it| it.is_misfired), Some(true));
  assert_eq!(
    scene.count_events(|kind| matches!(kind, WeaponEventKind::Shot { is_misfired: true, .. })),
    1
  );

  scene.command(WeaponCommand::Fire { is_down: true });
  scene.command(WeaponCommand::Fire { is_down: false });
  scene.run(0.1);
  assert_eq!(
    scene.count_events(|kind| *kind == WeaponEventKind::EmptyClick { is_misfired: true }),
    1
  );

  scene.command(WeaponCommand::Reload);
  scene.run(1.6);

  assert_eq!(scene.get_item(rifle).map(|it| it.is_misfired), Some(false));
  assert_eq!(scene.get_rounds(rifle).0, 30);
}

#[test]
fn aiming_raises_the_aimed_idle_and_a_reload_lowers_it() {
  let (mut scene, _) = drawn_rifle(10);

  scene.give(FMJ);
  scene.command(WeaponCommand::Aim { is_down: true });
  scene.run(0.01);

  assert!(scene.get_hand().is_zoomed);
  assert_eq!(
    scene.get_hand().motion.as_ref().map(|it| it.alias.as_str()),
    Some("anm_idle_aim")
  );

  scene.command(WeaponCommand::Reload);
  scene.run(0.01);
  assert!(!scene.get_hand().is_zoomed);
  assert_eq!(scene.get_hand().state, WeaponState::Reload);
}

#[test]
fn a_pump_opens_loads_shell_by_shell_and_closes() {
  let mut scene: Scene = Scene::new();
  let pump: ObjectId = scene.give(PUMP);

  scene.give(BUCK);
  scene.activate(scene.player, pump);
  scene.run(0.6);
  scene.command(WeaponCommand::Reload);
  scene.run(3.0);

  assert_eq!(scene.get_hand().state, WeaponState::Idle);
  assert_eq!(scene.get_rounds(pump), (4, 0));
  assert_eq!(scene.list_boxes(BUCK), [6]);
  assert_eq!(scene.count_events(|kind| *kind == WeaponEventKind::Open), 1);
  assert_eq!(scene.count_events(|kind| *kind == WeaponEventKind::AddCartridge), 4);
  assert_eq!(
    scene.count_events(|kind| matches!(kind, WeaponEventKind::Close { .. })),
    1
  );
}

#[test]
fn the_trigger_stops_a_shell_by_shell_reload_after_one_more_shell() {
  let mut scene: Scene = Scene::new();
  let pump: ObjectId = scene.give(PUMP);

  scene.give(BUCK);
  scene.activate(scene.player, pump);
  scene.run(0.6);
  scene.command(WeaponCommand::Reload);
  scene.run(0.9);
  assert_eq!(scene.get_rounds(pump).0, 1, "open, then one shell added");

  scene.command(WeaponCommand::Fire { is_down: true });
  scene.command(WeaponCommand::Fire { is_down: false });
  scene.run(0.5);

  assert_eq!(scene.get_hand().state, WeaponState::Idle);
  assert_eq!(scene.get_rounds(pump).0, 2);
}

#[test]
fn another_slot_taken_hides_the_drawn_weapon_before_its_own_shows() {
  let (mut scene, rifle) = drawn_rifle(30);
  let pump: ObjectId = scene.give(PUMP);

  scene.run(0.01);
  assert_eq!(
    (scene.get_hand().item, scene.get_hand().state),
    (rifle, WeaponState::Idle),
    "a weapon carried out of hand leaves the drawn one as it was"
  );

  scene.activate(scene.player, pump);
  scene.run(0.01);

  assert_eq!(scene.get_hand().item, rifle);
  assert_eq!(scene.get_hand().state, WeaponState::Hiding);

  scene.run(0.45);

  assert_eq!(scene.get_hand().item, pump);
  assert_eq!(scene.get_hand().state, WeaponState::Showing);
  assert_eq!(scene.count_events(|kind| *kind == WeaponEventKind::Hide), 1);
  assert_eq!(scene.count_events(|kind| *kind == WeaponEventKind::Show), 2);
}
