use xrf_game_contract::WeaponCommand;
use xrf_game_objects::{EntityName, ObjectAmmo, ObjectCreature, ObjectId, ObjectTrader};

use crate::event::weapon_event_kind::WeaponEventKind;
use crate::hud::weapon_action::WeaponAction;
use crate::state::weapon_state::WeaponState;
use crate::tests::fixtures::{AP, BUCK, DEFINITIONS, FMJ, PUMP, RIFLE, SHOTGUN, configs_of};
use crate::tests::scene::Scene;

fn drawn_rifle(rounds: u16) -> (Scene, ObjectId) {
  let mut scene: Scene = Scene::new();
  let rifle: ObjectId = scene.give(RIFLE);

  scene.load(rifle, rounds, 0);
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
fn a_weapon_without_a_motion_that_ends_draws_reloads_and_holsters_at_once() {
  let is_timed = |line: &str| -> bool {
    ["draw", "holster", "reload", "open", "add_cartridge", "close"]
      .iter()
      .any(|action| line.contains(&format!("motions.{action}.motion")))
  };
  let lacking: Vec<String> = DEFINITIONS
    .lines()
    .filter(|line| !is_timed(line) && !line.starts_with("motions.reload."))
    .map(String::from)
    .collect();
  let looping: Vec<String> = DEFINITIONS
    .lines()
    .map(|line| match line.split_once(" = ") {
      Some((key, _)) if is_timed(line) => format!("{key} = hand_idle"),
      _ => String::from(line),
    })
    .collect();

  for definitions in [lacking, looping] {
    let mut scene: Scene = Scene::new();

    scene.configs = configs_of(&definitions.join("\n"));

    // The pump is drawn only once the rifle is put away.
    for (entity, ammo, size) in [(RIFLE, FMJ, 30), (PUMP, BUCK, 4)] {
      let weapon: ObjectId = scene.give(entity);

      scene.give(ammo);
      scene.load(weapon, 1, 0);
      scene.activate(scene.player, weapon);
      scene.run(0.1);
      assert_eq!(scene.get_hand().item, weapon);
      assert_eq!(scene.get_hand().state, WeaponState::Idle, "{entity} is drawn");

      scene.command(WeaponCommand::Reload);
      scene.run(0.2);
      assert_eq!(scene.get_rounds(weapon), size, "{entity} is loaded");
      assert_eq!(scene.get_hand().state, WeaponState::Idle);
      assert!(!scene.get_hand().is_pending);
    }
  }
}

#[test]
fn a_looping_motion_of_the_sights_or_the_fire_mode_holds_nothing_up() {
  let mut scene: Scene = Scene::new();

  scene.configs = configs_of(&DEFINITIONS.replace(
    "motions.aim.motion = hand_aim",
    "motions.aim.motion = hand_idle\nmotions.aim_start.motion = hand_idle\nmotions.aim_end.motion = \
     hand_idle\nmotions.switch_mode.motion = hand_idle",
  ));

  let rifle: ObjectId = scene.give(RIFLE);

  scene.activate(scene.player, rifle);
  scene.run(0.6);

  for is_down in [true, false] {
    scene.command(WeaponCommand::Aim { is_down });
    scene.run(0.01);
    assert_eq!(scene.get_hand().is_aiming, is_down);
    assert_eq!(scene.get_hand().state, WeaponState::Idle);
  }

  scene.command(WeaponCommand::FireMode { is_next: true });
  scene.run(0.01);
  assert_eq!(scene.get_item(rifle).map(|it| it.fire_mode), Some(0));
  assert!(!scene.get_hand().is_pending);
}

#[test]
fn a_shot_without_a_motion_that_ends_leaves_the_weapon_idle() {
  for shot in ["", "motions.shot.motion = hand_idle\n"] {
    let mut scene: Scene = Scene::new();

    scene.configs = configs_of(&DEFINITIONS.replace("motions.shot.motion = hand_shoot\n", shot));

    let rifle: ObjectId = scene.give(RIFLE);

    scene.load(rifle, 30, 0);
    scene.activate(scene.player, rifle);
    scene.run(0.6);
    scene.command(WeaponCommand::Fire { is_down: true });
    scene.run(0.01);
    scene.command(WeaponCommand::Fire { is_down: false });
    scene.run(0.3);

    assert!(scene.get_rounds(rifle) < 30);
    assert_eq!(scene.get_hand().state, WeaponState::Idle);
  }
}

#[test]
fn the_sights_let_go_during_a_fire_mode_switch_leave_it_to_end() {
  for lowering in ["", "\nmotions.aim_end.motion = hand_close"] {
    let mut scene: Scene = Scene::new();

    scene.configs = configs_of(&DEFINITIONS.replace(
      "motions.aim.motion = hand_aim",
      &format!("motions.aim.motion = hand_aim\nmotions.switch_mode.motion = hand_close{lowering}"),
    ));

    let rifle: ObjectId = scene.give(RIFLE);

    scene.activate(scene.player, rifle);
    scene.run(0.6);
    scene.command(WeaponCommand::Aim { is_down: true });
    scene.command(WeaponCommand::FireMode { is_next: true });
    scene.run(0.1);
    scene.command(WeaponCommand::Aim { is_down: false });
    scene.run(0.1);
    assert!(!scene.get_hand().is_aiming);
    assert!(scene.get_hand().is_pending, "the switch lasts 400 ms");

    scene.run(0.4);
    assert_eq!(scene.get_item(rifle).map(|it| it.fire_mode), Some(0));
    assert!(!scene.get_hand().is_pending);
    assert_eq!(
      scene.get_hand().motion.as_ref().map(|it| it.action),
      Some(WeaponAction::Idle)
    );
  }
}

#[test]
fn automatic_fire_spends_a_round_each_shot_time_until_let_go() {
  let (mut scene, rifle) = drawn_rifle(30);

  scene.command(WeaponCommand::Fire { is_down: true });
  scene.run(0.5);
  scene.command(WeaponCommand::Fire { is_down: false });
  scene.run(0.3);

  let rounds: u16 = scene.get_rounds(rifle);
  let spent: usize = usize::from(30 - rounds);

  assert!(
    (5..=6).contains(&spent),
    "about one shot in each 100 ms held, {spent} spent"
  );
  assert_eq!(
    scene.count_events(|kind| matches!(kind, WeaponEventKind::Shot { .. })),
    spent
  );
  assert_eq!(
    scene.count_events(|kind| matches!(kind, WeaponEventKind::Shot { rounds: left, .. } if *left == rounds)),
    1,
    "each shot tells the rounds it left"
  );
  assert_eq!(scene.get_hand().state, WeaponState::Idle);

  let condition: f32 = scene.objects.get_items().get(rifle).expect("an item").condition;

  assert!(
    (condition - (1.0 - 0.001 * spent as f32)).abs() < 1e-5,
    "each shot wears 0.001"
  );
}

#[test]
fn a_held_gun_fires_each_shot_by_the_time_of_shots_and_a_tick_later_at_most() {
  for shots in [1, 2, 6, 25] {
    let (mut scene, rifle) = drawn_rifle(30);
    let time: f32 = scene
      .configs
      .get(&EntityName::new(RIFLE))
      .expect("the rifle")
      .get_time_of_shots(shots);

    let tick: f32 = Scene::STEP.as_secs_f32();
    let mut ticks: u32 = 0;

    scene.command(WeaponCommand::Fire { is_down: true });

    while scene.get_rounds(rifle) == 30 {
      scene.step();
    }

    while u32::from(30 - scene.get_rounds(rifle)) < shots {
      scene.step();
      ticks += 1;
    }

    let last: f32 = ticks as f32 * tick;

    assert!(
      (time - 1e-3..=time + tick + 1e-3).contains(&last),
      "shot {shots} left {last} s after the first, not {time}"
    );
  }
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
  assert_eq!(scene.get_rounds(rifle), 29);

  scene.command(WeaponCommand::FireMode { is_next: true });
  scene.command(WeaponCommand::Fire { is_down: true });
  scene.run(0.5);
  scene.command(WeaponCommand::Fire { is_down: false });
  scene.run(0.1);
  assert_eq!(scene.get_rounds(rifle), 26, "a burst of three");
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
    scene.get_rounds(rifle),
    25,
    "the magazine fills at the motion's mark, not at once"
  );

  scene.run(1.5);

  assert_eq!(scene.get_hand().state, WeaponState::Idle);
  assert_eq!(scene.get_rounds(rifle), 30);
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
  assert_eq!(other.get_rounds(rifle), 12);
}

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
  assert_eq!(scene.get_rounds(rifle), 30);
  // The box fills with the unloaded rounds. The rest is lost rather than boxed, as `UnloadMagazine` creates no box.
  assert_eq!(scene.list_boxes(FMJ), [30]);

  let (mut empty, rifle) = drawn_rifle(0);

  make_unlimited(&mut empty, 1.0);
  empty.command(WeaponCommand::Reload);
  empty.run(1.6);
  assert_eq!(empty.get_rounds(rifle), 30, "no box carried at all");
}

#[test]
fn a_dead_holder_or_a_round_that_may_not_be_unlimited_loads_only_from_boxes() {
  let (mut dead, rifle) = drawn_rifle(12);

  make_unlimited(&mut dead, 0.0);
  dead.command(WeaponCommand::Reload);
  dead.run(1.6);
  assert_eq!(dead.get_rounds(rifle), 12, "the dead are not unlimited");

  let mut scene: Scene = Scene::new();
  let pump: ObjectId = scene.give(PUMP);

  make_unlimited(&mut scene, 1.0);
  scene.activate(scene.player, pump);
  scene.run(0.6);
  scene.command(WeaponCommand::Reload);
  scene.run(3.0);
  assert_eq!(scene.get_rounds(pump), 0, "buckshot says it can not be unlimited");
}

#[test]
fn an_unlimited_holder_loads_from_boxes_the_type_it_changes_to_that_may_not_be_unlimited() {
  let mut scene: Scene = Scene::new();

  scene.configs = configs_of(&DEFINITIONS.replace(
    "[weapon.wpn_spas12]\ngun.ammo = ammo_12x70_buck",
    "[weapon.wpn_spas12]\ngun.ammo = ammo_12x70_buck, ammo_5_45x39_ap",
  ));

  let pump: ObjectId = scene.give(PUMP);

  scene.give(BUCK);

  let carried: u16 = scene.list_boxes(BUCK)[0];

  make_unlimited(&mut scene, 1.0);
  scene.load(pump, 2, 1);
  scene.activate(scene.player, pump);
  scene.run(0.6);
  scene.command(WeaponCommand::NextAmmoType);
  scene.run(3.0);

  assert_eq!((scene.get_ammo_type(pump), scene.get_rounds(pump)), (0, 4));
  assert_eq!(scene.list_boxes(BUCK), [carried - 4]);
}

#[test]
fn the_next_ammo_type_unloads_the_loaded_rounds_into_a_new_box() {
  let (mut scene, rifle) = drawn_rifle(12);

  scene.give(AP);
  scene.command(WeaponCommand::NextAmmoType);
  scene.run(1.6);

  assert_eq!(scene.get_hand().state, WeaponState::Idle);
  assert_eq!(scene.get_rounds(rifle), 30);
  assert_eq!(scene.get_ammo_type(rifle), 1);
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

  assert_eq!(scene.get_rounds(rifle), 9, "the jamming round is spent");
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
  assert_eq!(scene.get_rounds(rifle), 30);
}

#[test]
fn aiming_raises_the_aimed_idle_and_a_reload_lowers_it() {
  let (mut scene, _) = drawn_rifle(10);

  scene.give(FMJ);
  scene.command(WeaponCommand::Aim { is_down: true });
  scene.run(0.01);

  assert!(scene.get_hand().is_aiming);
  assert_eq!(
    scene.get_hand().motion.as_ref().map(|it| it.action),
    Some(WeaponAction::Aim)
  );

  scene.command(WeaponCommand::Reload);
  scene.run(0.01);
  assert!(!scene.get_hand().is_aiming);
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
  assert_eq!(scene.get_rounds(pump), 4);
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
  assert_eq!(scene.get_rounds(pump), 1, "open, then one shell added");

  scene.command(WeaponCommand::Fire { is_down: true });
  scene.command(WeaponCommand::Fire { is_down: false });
  scene.run(0.5);

  assert_eq!(scene.get_hand().state, WeaponState::Idle);
  assert_eq!(scene.get_rounds(pump), 2);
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

#[test]
fn a_pump_takes_another_type_over_the_shells_in_its_tube_unless_it_is_full() {
  for (loaded, expected) in [(2, (1, 4)), (4, (0, 4))] {
    let mut scene: Scene = Scene::new();

    scene.configs = configs_of(&DEFINITIONS.replace(
      "[weapon.wpn_spas12]\ngun.ammo = ammo_12x70_buck",
      "[weapon.wpn_spas12]\ngun.ammo = ammo_12x70_buck, ammo_5_45x39_ap",
    ));

    let pump: ObjectId = scene.give(PUMP);

    scene.give(AP);
    scene.load(pump, loaded, 0);
    scene.activate(scene.player, pump);
    scene.run(0.6);
    scene.command(WeaponCommand::NextAmmoType);
    scene.run(3.0);

    assert_eq!((scene.get_ammo_type(pump), scene.get_rounds(pump)), expected);
    assert_eq!(scene.get_hand().next_ammo_type, None);
    assert_eq!(scene.get_hand().state, WeaponState::Idle);
  }
}

#[test]
fn an_empty_double_barrel_with_one_shell_of_each_type_loads_one_by_its_own_motion() {
  let mut scene: Scene = Scene::new();

  scene.configs = configs_of(&DEFINITIONS.replace(
    "[weapon.wpn_toz34]\ngun.ammo = ammo_12x70_buck",
    "[weapon.wpn_toz34]\ngun.ammo = ammo_12x70_buck, ammo_5_45x39_ap",
  ));

  let gun: ObjectId = scene.give(SHOTGUN);

  for ammo in [BUCK, AP] {
    let carried: ObjectId = scene.give(ammo);

    scene.objects.set_ammo(carried, ObjectAmmo { rounds: 1 });
  }

  scene.activate(scene.player, gun);
  scene.run(0.6);
  scene.command(WeaponCommand::Reload);
  scene.run(0.01);
  assert_eq!(scene.get_ammo_type(gun), 0, "a look at the boxes changes nothing");
  assert_eq!(
    scene.get_hand().motion.as_ref().map(|it| it.action),
    Some(WeaponAction::ReloadOne)
  );

  scene.run(1.5);
  assert_eq!((scene.get_ammo_type(gun), scene.get_rounds(gun)), (0, 1));
}

#[test]
fn a_double_barrel_fires_once_a_pull_and_shows_the_rounds_it_fires_and_loads() {
  let mut scene: Scene = Scene::new();
  let gun: ObjectId = scene.give(SHOTGUN);
  let play = |scene: &Scene| -> Option<(WeaponAction, Option<u16>)> {
    scene.get_hand().motion.as_ref().map(|it| (it.action, it.rounds))
  };

  scene.give(BUCK);
  scene.load(gun, 2, 0);
  scene.activate(scene.player, gun);
  scene.run(0.6);
  scene.command(WeaponCommand::Fire { is_down: true });
  scene.run(0.05);
  assert_eq!(play(&scene), Some((WeaponAction::Shot, None)));

  scene.run(1.0);
  assert_eq!(scene.get_rounds(gun), 1, "a held trigger fires no second round");

  scene.command(WeaponCommand::Fire { is_down: false });
  scene.command(WeaponCommand::Reload);
  scene.run(0.01);
  assert_eq!(play(&scene), Some((WeaponAction::ReloadOne, None)));
  scene.run(1.0);
  scene.command(WeaponCommand::Fire { is_down: true });
  scene.command(WeaponCommand::Fire { is_down: false });
  scene.run(1.0);
  scene.command(WeaponCommand::Fire { is_down: true });
  scene.run(0.05);
  assert_eq!(
    play(&scene),
    Some((WeaponAction::Shot, Some(1))),
    "the last round's own"
  );

  scene.command(WeaponCommand::Fire { is_down: false });
  scene.run(1.0);
  assert_eq!(play(&scene), Some((WeaponAction::Idle, Some(0))));
  scene.command(WeaponCommand::Reload);
  scene.run(0.01);
  assert_eq!(play(&scene), Some((WeaponAction::Reload, Some(0))), "both barrels");
}

#[test]
fn a_pump_that_began_its_reload_empty_closes_by_its_empty_motion() {
  for (rounds, expected) in [(0, Some(0)), (3, None)] {
    let mut scene: Scene = Scene::new();
    let pump: ObjectId = scene.give(PUMP);
    let mut closed: Option<Option<u16>> = None;

    scene.give(BUCK);
    scene.load(pump, rounds, 0);
    scene.activate(scene.player, pump);
    scene.run(0.6);
    scene.command(WeaponCommand::Reload);

    for _ in 0..300 {
      scene.run(0.01);

      if let Some(play) = &scene.get_hand().motion
        && play.action == WeaponAction::Close
      {
        closed = Some(play.rounds);
      }
    }

    assert_eq!(closed, Some(expected), "from {rounds} rounds");
  }
}

#[test]
fn a_pump_reloaded_with_its_trigger_held_fires_on_the_next_pull() {
  let mut scene: Scene = Scene::new();
  let pump: ObjectId = scene.give(PUMP);

  scene.give(BUCK);
  scene.load(pump, 4, 0);
  scene.activate(scene.player, pump);
  scene.run(0.6);
  scene.command(WeaponCommand::Fire { is_down: true });
  scene.run(0.05);
  assert_eq!(scene.get_rounds(pump), 3);
  scene.command(WeaponCommand::Reload);
  scene.run(0.1);
  scene.command(WeaponCommand::Fire { is_down: false });
  scene.run(3.0);
  assert_eq!(scene.get_rounds(pump), 4);

  scene.command(WeaponCommand::Fire { is_down: true });
  scene.run(0.05);
  assert_eq!(scene.get_rounds(pump), 3);
}
