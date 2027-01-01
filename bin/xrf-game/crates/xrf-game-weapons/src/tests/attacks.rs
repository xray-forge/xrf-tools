//! Second attack of a weapon, built in or of what is fitted in it.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use xrf_game_contract::WeaponCommand;
use xrf_game_definition::DefinitionReference;
use xrf_game_objects::{EntityName, ObjectId, ObjectItem, ObjectMagazine, ObjectWeapon};

use crate::config::weapon_config::WeaponConfig;
use crate::config::weapon_config_key::WeaponConfigKey;
use crate::config::weapon_configs::WeaponConfigs;
use crate::event::weapon_event_kind::WeaponEventKind;
use crate::state::weapon_attack::WeaponAttack;
use crate::state::weapon_state::WeaponState;
use crate::system::weapons::Weapons;
use crate::tests::fixtures::{DEFINITIONS, GROZA, PUMP, RIFLE, RIFLE_HUD, ROUND, UNDERBARREL, configs, configs_of};
use crate::tests::scene::Scene;

/// Draws a rifle with 30 rounds and a launcher with one, and returns the two.
fn drawn_with_launcher(scene: &mut Scene) -> (ObjectId, ObjectId) {
  let rifle: ObjectId = scene.give(RIFLE);
  let launcher: ObjectId = scene.fit(rifle, UNDERBARREL);

  scene.objects.set_item(
    launcher,
    ObjectItem {
      condition: ObjectItem::NEW_CONDITION,
    },
  );
  scene.load(rifle, 30, 0);
  scene.load(launcher, 1, 0);
  scene.activate(scene.player, rifle);
  scene.run(1.0);

  (rifle, launcher)
}

fn switch(scene: &mut Scene) {
  scene.command(WeaponCommand::SwitchAttack);
  scene.run(1.0);
}

fn pull(scene: &mut Scene) {
  scene.command(WeaponCommand::Fire { is_down: true });
  scene.command(WeaponCommand::Fire { is_down: false });
  scene.run(1.0);
}

fn get_condition(scene: &Scene, item: ObjectId) -> f32 {
  scene.objects.get_items().get(item).expect("an item").condition
}

fn find(configs: &WeaponConfigs, attachment: Option<&str>, is_secondary: bool) -> Option<WeaponConfig> {
  configs
    .find(&WeaponConfigKey {
      weapon: EntityName::new(RIFLE),
      attachment: attachment.map(EntityName::new),
      is_secondary,
    })
    .cloned()
}

#[test]
fn a_fitted_launcher_fires_and_wears_by_itself_and_leaves_the_weapon_as_it_was() {
  let mut scene: Scene = Scene::new();
  let (rifle, launcher) = drawn_with_launcher(&mut scene);

  scene.command(WeaponCommand::Aim { is_down: true });
  scene.run(0.1);
  switch(&mut scene);

  assert_eq!(scene.get_hand().attack, WeaponAttack::Fitted(launcher));
  assert_eq!(scene.get_hand().state, WeaponState::Idle);
  assert!(!scene.get_hand().is_aiming, "the sights are lowered");

  pull(&mut scene);

  let launches = scene.take_launches();

  assert_eq!(launches.len(), 1);
  assert_eq!((launches[0].weapon, launches[0].speed), (Some(rifle), 77.0));
  assert_eq!(scene.take_shots(), []);
  assert_eq!((scene.get_rounds(rifle), scene.get_rounds(launcher)), (30, 0));
  assert_eq!(get_condition(&scene, rifle), 1.0);
  assert!(get_condition(&scene, launcher) < 1.0);

  switch(&mut scene);
  pull(&mut scene);

  assert_eq!(scene.get_hand().attack, WeaponAttack::Primary);
  assert_eq!(scene.take_launches(), []);
  assert!(!scene.take_shots().is_empty());
  assert!(scene.get_rounds(rifle) < 30);
}

#[test]
fn an_attack_with_a_switch_motion_that_never_ends_is_ready_at_once() {
  let mut scene: Scene = Scene::new();

  scene.configs = configs_of(&DEFINITIONS.replace(
    "motions.switch_attack.motion = hand_close",
    "motions.switch_attack.motion = hand_idle",
  ));

  let (_, launcher) = drawn_with_launcher(&mut scene);

  switch(&mut scene);
  pull(&mut scene);

  assert_eq!(scene.get_hand().attack, WeaponAttack::Fitted(launcher));
  assert_eq!(scene.take_launches().len(), 1);
}

#[test]
fn a_second_attack_loads_its_own_rounds_by_itself_once_empty() {
  let mut scene: Scene = Scene::new();
  let (rifle, launcher) = drawn_with_launcher(&mut scene);
  let count_reloads = |scene: &Scene| scene.count_events(|kind| matches!(kind, WeaponEventKind::Reload { .. }));

  scene.give(ROUND);
  scene.load(rifle, 10, 0);
  switch(&mut scene);
  pull(&mut scene);
  scene.run(3.0);

  assert_eq!(count_reloads(&scene), 1, "after the shot, with the trigger let go");
  assert_eq!((scene.get_rounds(rifle), scene.get_rounds(launcher)), (10, 1));

  scene.load(launcher, 0, 0);
  pull(&mut scene);
  scene.run(3.0);

  assert_eq!(count_reloads(&scene), 2, "at a pull with nothing loaded");
  assert_eq!(
    scene.count_events(|kind| matches!(kind, WeaponEventKind::EmptyClick { .. })),
    0
  );
}

#[test]
fn a_built_in_attack_has_a_magazine_beside_the_weapons() {
  let mut scene: Scene = Scene::new();
  let groza: ObjectId = scene.give(GROZA);
  let magazine: ObjectMagazine = ObjectMagazine {
    item: groza,
    is_secondary: true,
  };

  scene.load(groza, 20, 0);
  scene.give(ROUND);
  scene.activate(scene.player, groza);
  scene.run(1.0);
  switch(&mut scene);

  assert_eq!(scene.get_hand().attack, WeaponAttack::BuiltIn);
  assert_eq!(scene.objects.get_magazine(magazine), None, "nothing was ever loaded");

  scene.command(WeaponCommand::Reload);
  scene.run(3.0);

  assert_eq!(
    scene.objects.get_magazine(magazine),
    Some(&ObjectWeapon {
      rounds: 1,
      ammo_type: 0
    })
  );

  pull(&mut scene);

  assert_eq!(scene.take_launches().len(), 1);
  assert_eq!(scene.get_rounds(groza), 20);
}

#[test]
fn a_second_attack_never_jams_and_the_weapons_jam_waits_for_it() {
  let mut scene: Scene = Scene::new();
  let (rifle, _) = drawn_with_launcher(&mut scene);

  let hook_calls: Arc<AtomicUsize> = scene.jam_every_shot();

  pull(&mut scene);
  assert!(scene.get_item(rifle).expect("a row").is_misfired);

  switch(&mut scene);
  pull(&mut scene);

  assert_eq!(scene.take_launches().len(), 1);
  assert!(scene.get_item(rifle).expect("a row").is_misfired);
  assert_eq!(
    hook_calls.load(Ordering::Relaxed),
    1,
    "asked for the weapon's shot alone"
  );
}

#[test]
fn taking_the_launcher_off_puts_the_weapon_back_to_its_own_attack_and_unloads_it() {
  let mut scene: Scene = Scene::new();
  let (rifle, launcher) = drawn_with_launcher(&mut scene);

  switch(&mut scene);
  scene.objects.transfer(launcher, Some(scene.player), 0);
  scene.settle_transfers();
  scene.run(0.1);

  assert_eq!(scene.get_hand().attack, WeaponAttack::Primary);
  assert_eq!(scene.get_rounds(launcher), 0);
  assert_eq!(scene.get_rounds(rifle), 30, "the weapon's own stay in it");
  assert_eq!(scene.list_boxes(ROUND), [1]);

  switch(&mut scene);
  assert_eq!(scene.get_hand().attack, WeaponAttack::Primary, "it has no other");
}

#[test]
fn a_launcher_in_an_attachment_of_the_weapon_fires_and_is_unloaded_once_that_one_is_off() {
  let mut scene: Scene = Scene::new();
  let (rifle, launcher) = drawn_with_launcher(&mut scene);
  let adapter: ObjectId = scene.fit(rifle, "adapter");

  scene.objects.transfer(launcher, Some(adapter), 0);
  scene.settle_transfers();
  assert_eq!(scene.get_rounds(launcher), 1, "it is still in the weapon");

  switch(&mut scene);
  assert_eq!(scene.get_hand().attack, WeaponAttack::Fitted(launcher));

  pull(&mut scene);
  assert_eq!(scene.take_launches().len(), 1);

  scene.load(launcher, 1, 0);
  scene.objects.transfer(adapter, Some(scene.player), 0);
  scene.settle_transfers();
  scene.run(0.1);

  assert_eq!(scene.get_hand().attack, WeaponAttack::Primary);
  assert_eq!((scene.get_rounds(launcher), scene.list_boxes(ROUND)), (0, vec![1]));
}

#[test]
fn a_launcher_put_loose_in_an_attachment_of_the_weapon_is_unloaded() {
  let mut scene: Scene = Scene::new();
  let (rifle, launcher) = drawn_with_launcher(&mut scene);
  let bag: ObjectId = scene.fit(rifle, "bag");

  scene.inventory.loose.push(launcher);
  scene.objects.transfer(launcher, Some(bag), 0);
  scene.settle_transfers();

  assert_eq!((scene.get_rounds(launcher), scene.list_boxes(ROUND)), (0, vec![1]));
}

#[test]
fn taking_the_launcher_off_while_it_is_loaded_or_fires_loses_no_round() {
  for (rounds, command) in [
    (0, WeaponCommand::Reload),
    (1, WeaponCommand::Fire { is_down: true }),
    (1, WeaponCommand::SwitchAttack),
  ] {
    let mut scene: Scene = Scene::new();
    let (rifle, launcher) = drawn_with_launcher(&mut scene);

    scene.give(ROUND);
    scene.load(launcher, rounds, 0);
    switch(&mut scene);
    scene.command(command);
    scene.run(0.05);

    let launched: usize = scene.take_launches().len();

    scene.objects.transfer(launcher, Some(scene.player), 0);
    scene.settle_transfers();
    scene.run(4.0);

    let carried: u16 = scene.list_boxes(ROUND).iter().sum();

    assert_eq!(usize::from(carried) + launched, 5 + usize::from(rounds), "{command:?}");
    assert_eq!(scene.get_rounds(launcher), 0, "{command:?}");
    assert_eq!(scene.get_rounds(rifle), 30, "{command:?}");
    assert_eq!(
      (scene.get_hand().attack, scene.get_hand().state),
      (WeaponAttack::Primary, WeaponState::Idle),
      "{command:?}"
    );
  }
}

#[test]
fn a_launcher_fitted_or_taken_off_starts_an_idle_that_the_other_hud_has() {
  let mut scene: Scene = Scene::new();

  scene.configs = configs_of(&DEFINITIONS.replace(
    "\n\n[weapon_hud.wpn_ak74_hud_fitted]",
    "\nempty_motions.idle.motion = hand_idle_doun\n\n[weapon_hud.wpn_ak74_hud_fitted]",
  ));

  let rifle: ObjectId = scene.give(RIFLE);
  let get_rounds = |scene: &Scene| scene.get_hand().motion.as_ref().expect("an idle").rounds;

  scene.activate(scene.player, rifle);
  scene.run(1.0);
  assert_eq!(get_rounds(&scene), Some(0));

  scene.fit(rifle, UNDERBARREL);
  scene.run(0.1);
  assert_eq!(
    get_rounds(&scene),
    None,
    "the hud of a rifle with a launcher has no empty idle"
  );
}

#[test]
fn an_empty_weapon_that_loads_by_itself_round_by_round_idles_with_nothing_to_load() {
  let mut scene: Scene = Scene::new();

  scene.configs = configs_of(&DEFINITIONS.replace(
    "gun.reload.is_by_round = true",
    "gun.reload.is_by_round = true\ngun.reload.is_automatic = true",
  ));

  let pump: ObjectId = scene.give(PUMP);

  scene.load(pump, 1, 0);
  scene.activate(scene.player, pump);
  scene.run(1.0);
  pull(&mut scene);

  assert_eq!(scene.get_rounds(pump), 0);
  assert_eq!(scene.get_hand().state, WeaponState::Idle);
}

#[test]
fn a_launcher_dropped_or_put_away_gives_its_round_to_who_had_it() {
  let mut scene: Scene = Scene::new();
  let (rifle, launcher) = drawn_with_launcher(&mut scene);

  scene.give(ROUND);
  scene.objects.transfer(launcher, None, 0);
  scene.settle_transfers();
  assert_eq!(scene.get_rounds(launcher), 0);
  assert_eq!(scene.list_boxes(ROUND), [5, 1], "the full box has no room");

  scene.objects.transfer(launcher, Some(rifle), 0);
  scene.load(launcher, 1, 0);
  scene.objects.transfer(rifle, None, 0);
  scene.settle_transfers();
  assert_eq!(scene.get_rounds(launcher), 1, "it went with the weapon it is in");
  assert_eq!(scene.list_boxes(ROUND), [5, 1]);

  // Nobody is there to take the round.
  scene.objects.transfer(launcher, None, 0);
  scene.settle_transfers();
  assert_eq!(scene.get_rounds(launcher), 1);

  scene.objects.transfer(launcher, Some(scene.player), 0);
  scene.settle_transfers();
  assert_eq!(scene.get_rounds(launcher), 0);
  assert_eq!(scene.list_boxes(ROUND), [5, 2]);
}

#[test]
fn a_weapon_in_new_hands_is_drawn_in_its_own_attack() {
  let mut scene: Scene = Scene::new();
  let (rifle, _) = drawn_with_launcher(&mut scene);
  let stalker: ObjectId = scene.add_holder("stalker");

  switch(&mut scene);
  scene.objects.transfer(rifle, Some(stalker), 0);
  scene.settle_transfers();
  scene.activate(stalker, rifle);
  scene.run(1.0);

  assert_eq!(
    scene.get_holder(stalker).hand.as_ref().expect("a weapon drawn").attack,
    WeaponAttack::Primary
  );
}

#[test]
fn a_weapon_drawn_without_its_launcher_forgets_the_attack() {
  let mut scene: Scene = Scene::new();
  let (rifle, launcher) = drawn_with_launcher(&mut scene);
  let pump: ObjectId = scene.give(PUMP);

  switch(&mut scene);
  scene.activate(scene.player, pump);
  scene.run(2.0);
  scene.objects.transfer(launcher, Some(scene.player), 0);
  scene.activate(scene.player, rifle);
  scene.run(2.0);

  assert!(!scene.get_item(rifle).expect("a row").is_secondary);
}

#[test]
fn a_weapon_is_drawn_in_the_attack_it_was_last_in() {
  let mut scene: Scene = Scene::new();
  let (rifle, launcher) = drawn_with_launcher(&mut scene);
  let pump: ObjectId = scene.give(PUMP);

  switch(&mut scene);
  scene.activate(scene.player, pump);
  scene.run(2.0);
  assert_eq!(scene.get_hand().attack, WeaponAttack::Primary);

  scene.activate(scene.player, rifle);
  scene.run(2.0);
  assert_eq!(scene.get_hand().attack, WeaponAttack::Fitted(launcher));
}

#[test]
fn a_weapon_is_switched_only_while_idle() {
  let mut scene: Scene = Scene::new();
  let (rifle, _) = drawn_with_launcher(&mut scene);

  scene.load(rifle, 1, 0);
  scene.give("ammo_5_45x39_fmj");
  scene.command(WeaponCommand::Reload);
  scene.run(0.1);
  assert_eq!(scene.get_hand().state, WeaponState::Reload);
  scene.command(WeaponCommand::SwitchAttack);
  scene.run(0.1);

  assert_eq!(scene.get_hand().attack, WeaponAttack::Primary);
}

#[test]
fn the_hands_look_and_sound_as_the_weapon_says_for_what_is_fitted() {
  let configs: WeaponConfigs = configs();
  let bare: WeaponConfig = find(&configs, None, false).expect("its own attack");
  let own: WeaponConfig = find(&configs, Some(UNDERBARREL), false).expect("its own attack");
  let second: WeaponConfig = find(&configs, Some(UNDERBARREL), true).expect("a second attack");
  let reload: WeaponEventKind = WeaponEventKind::Reload {
    is_empty: true,
    is_misfired: false,
    is_single: false,
  };
  let get_sound = |event: WeaponEventKind| second.find_sound(event, false).map(DefinitionReference::get_name);

  assert_eq!(find(&configs, None, true), None);
  assert_eq!(bare.hud.as_deref(), Some(RIFLE_HUD));
  assert_eq!(own.hud.as_deref(), Some("wpn_ak74_hud_fitted"));
  assert_eq!(second.hud.as_deref(), Some("wpn_ak74_hud_secondary"));
  assert_eq!(second.hud_field_of_view, bare.hud_field_of_view);
  assert_eq!(second.aim_hands_time, bare.aim_hands_time);
  assert_eq!(second.sight, bare.sight, "it has none of its own");
  assert_eq!(get_sound(reload), Some("ak74_reload_empty"));
  assert_eq!(get_sound(WeaponEventKind::EmptyClick { is_misfired: false }), None);
  assert_eq!(
    second.find_sound(
      WeaponEventKind::Shot {
        is_first: true,
        is_misfired: false,
        is_suppressed: false,
        rounds: 0,
      },
      true,
    ),
    second.sounds.shot.as_ref(),
    "the attachment's own, which the weapon does not replace"
  );
  assert_eq!(
    configs.list_huds(&EntityName::new(RIFLE)).count(),
    5,
    "its own, and two for each attachment with a second attack"
  );
}

#[test]
fn an_attachment_comes_before_what_is_built_in() {
  let mut scene: Scene = Scene::new();
  let groza: ObjectId = scene.give(GROZA);
  let entity: EntityName = EntityName::new(GROZA);

  assert_eq!(
    Weapons::find_secondary(&scene.configs, &entity, &scene.objects, &[]),
    Some(WeaponAttack::BuiltIn)
  );

  let launcher: ObjectId = scene.fit(groza, UNDERBARREL);

  assert_eq!(
    Weapons::find_secondary(&scene.configs, &entity, &scene.objects, &[launcher]),
    Some(WeaponAttack::Fitted(launcher))
  );
}
