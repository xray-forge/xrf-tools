use xrf_game_contract::{SoundKind, WeaponCommand};
use xrf_game_objects::ObjectId;

use crate::config::weapon_kind::WeaponKind;
use crate::event::weapon_event_kind::WeaponEventKind;
use crate::system::weapons::Weapons;
use crate::tests::fixtures::{BUCK, FMJ, PUMP, RIFLE};
use crate::tests::scene::Scene;

/// A scene whose actor holds the rifle drawn with `rounds` of its first ammo, its draw sound taken.
fn drawn_rifle(rounds: u16) -> Scene {
  let mut scene: Scene = Scene::new();
  let rifle: ObjectId = scene.give(RIFLE);

  scene.load(rifle, (rounds, 0));
  scene.activate(scene.player, rifle);
  scene.run(0.6);
  assert_eq!(scene.take_sounds(), ["weapons\\generic_draw"]);

  scene
}

#[test]
fn the_first_shot_plays_its_own_line_and_later_ones_every_layer_of_the_shot() {
  let mut scene: Scene = drawn_rifle(30);

  scene.command(WeaponCommand::Fire { is_down: true });
  scene.run(0.15);
  scene.command(WeaponCommand::Fire { is_down: false });
  scene.run(0.01);

  let sounds: Vec<String> = scene.take_sounds();

  assert_eq!(sounds.len(), 3, "{sounds:?}");
  assert_eq!(sounds[0], "weapons\\ak74_first");
  assert!(
    ["weapons\\ak74_shot", "weapons\\ak74_shot1"].contains(&sounds[1].as_str()),
    "one variant of the first layer: {sounds:?}"
  );
  assert_eq!(sounds[2], "weapons\\ak74_tail");
}

#[test]
fn an_empty_magazine_reloads_with_its_empty_line_and_clicks_on_the_trigger() {
  let mut scene: Scene = drawn_rifle(0);

  scene.command(WeaponCommand::Fire { is_down: true });
  scene.command(WeaponCommand::Fire { is_down: false });
  scene.run(0.01);
  assert_eq!(scene.take_sounds(), ["weapons\\generic_empty"]);

  scene.give(FMJ);
  scene.command(WeaponCommand::Reload);
  scene.run(0.01);
  assert_eq!(scene.take_sounds(), ["weapons\\ak74_reload_empty"]);
}

#[test]
fn a_pump_sounds_each_stage_of_its_reload() {
  let mut scene: Scene = Scene::new();
  let pump: ObjectId = scene.give(PUMP);

  scene.give(BUCK);
  scene.activate(scene.player, pump);
  scene.run(0.6);
  scene.command(WeaponCommand::Reload);
  scene.run(3.0);

  assert_eq!(
    scene.take_sounds(),
    [
      "weapons\\spas12_open",
      "weapons\\spas12_add",
      "weapons\\spas12_add",
      "weapons\\spas12_add",
      "weapons\\spas12_add",
      "weapons\\spas12_close",
    ],
    "no draw line, so the draw is silent"
  );
}

#[test]
fn the_actors_lines_come_first_and_a_double_barrel_reloads_on_its_own_two() {
  let shot = |is_first: bool, is_misfired: bool| {
    Weapons::list_sound_keys(
      WeaponEventKind::Shot { is_first, is_misfired },
      WeaponKind::Magazined,
      true,
    )
  };
  let reload = |is_empty: bool, is_single: bool, weapon: WeaponKind| {
    Weapons::list_sound_keys(
      WeaponEventKind::Reload {
        is_empty,
        is_misfired: false,
        is_single,
      },
      weapon,
      true,
    )
  };

  assert_eq!(
    shot(true, true),
    [
      "snd_shot_misfire_actor",
      "snd_shoot_actor_first",
      "snd_shoot_actor",
      "snd_shot_misfire",
      "snd_shoot"
    ]
  );
  assert_eq!(shot(false, false), ["snd_shoot_actor", "snd_shoot"]);
  assert_eq!(
    reload(true, false, WeaponKind::Magazined),
    [
      "snd_reload_empty_actor",
      "snd_reload_actor",
      "snd_reload_empty",
      "snd_reload"
    ]
  );
  assert_eq!(
    Weapons::list_sound_keys(
      WeaponEventKind::Shot {
        is_first: true,
        is_misfired: true
      },
      WeaponKind::Magazined,
      false
    ),
    ["snd_shot_misfire", "snd_shoot"],
    "another holder plays none of the actor's own lines"
  );
  assert_eq!(reload(true, false, WeaponKind::DoubleBarrel), ["snd_reload"]);
  assert_eq!(reload(false, true, WeaponKind::DoubleBarrel), ["snd_reload_1"]);
}

#[test]
fn a_weapons_sounds_say_what_they_are() {
  let mut scene: Scene = Scene::new();
  let rifle: ObjectId = scene.give(RIFLE);

  scene.load(rifle, (1, 0));
  scene.activate(scene.player, rifle);
  scene.run(0.6);
  assert_eq!(scene.take_sound_kinds(), [SoundKind::WeaponDraw]);

  scene.command(WeaponCommand::Fire { is_down: true });
  scene.command(WeaponCommand::Fire { is_down: false });
  scene.run(0.3);
  assert_eq!(scene.take_sound_kinds(), [SoundKind::WeaponShot]);

  scene.command(WeaponCommand::Fire { is_down: true });
  scene.command(WeaponCommand::Fire { is_down: false });
  scene.run(0.01);
  assert_eq!(scene.take_sound_kinds(), [SoundKind::WeaponEmptyClick]);

  scene.give(FMJ);
  scene.command(WeaponCommand::Reload);
  scene.run(0.01);
  assert_eq!(scene.take_sound_kinds(), [SoundKind::WeaponReload]);
}

#[test]
fn every_event_gives_its_sound_kind_and_handling_a_weapon_is_never_a_shot() {
  for (event, kind) in [
    (WeaponEventKind::Show, SoundKind::WeaponDraw),
    (WeaponEventKind::Hide, SoundKind::WeaponHolster),
    (
      WeaponEventKind::Shot {
        is_first: true,
        is_misfired: false,
      },
      SoundKind::WeaponShot,
    ),
    (
      WeaponEventKind::EmptyClick { is_misfired: false },
      SoundKind::WeaponEmptyClick,
    ),
    (
      WeaponEventKind::Reload {
        is_empty: false,
        is_misfired: false,
        is_single: true,
      },
      SoundKind::WeaponReload,
    ),
    (WeaponEventKind::SwitchMode, SoundKind::WeaponReload),
    (WeaponEventKind::Open, SoundKind::WeaponReload),
    (WeaponEventKind::AddCartridge, SoundKind::WeaponReload),
    (WeaponEventKind::Close { is_empty: false }, SoundKind::WeaponReload),
  ] {
    assert_eq!(Weapons::get_sound_kind(event), kind, "{event:?}");
  }
}
