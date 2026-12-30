use xrf_game_contract::{SoundKind, WeaponCommand};
use xrf_game_objects::ObjectId;

use crate::definition::weapon_player_sounds::WeaponPlayerSounds;
use crate::definition::weapon_sound_layer::WeaponSoundLayer;
use crate::definition::weapon_sounds::WeaponSounds;
use crate::event::weapon_event_kind::WeaponEventKind;
use crate::system::weapons::Weapons;
use crate::tests::fixtures::{BUCK, FMJ, PUMP, RIFLE};
use crate::tests::scene::Scene;

fn drawn_rifle(rounds: u16) -> Scene {
  let mut scene: Scene = Scene::new();
  let rifle: ObjectId = scene.give(RIFLE);

  scene.load(rifle, rounds, 0);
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

fn layers(file: &str) -> Vec<WeaponSoundLayer> {
  vec![WeaponSoundLayer {
    files: vec![String::from(file)],
    volume: 1.0,
  }]
}

fn played(sounds: &WeaponSounds, event: WeaponEventKind, is_player: bool) -> String {
  sounds
    .find_played(event, is_player)
    .iter()
    .flat_map(|layer| layer.files.clone())
    .collect()
}

#[test]
fn a_shot_falls_back_through_the_players_own_sounds_and_then_everyones() {
  let misfired: WeaponEventKind = WeaponEventKind::Shot {
    is_first: true,
    is_misfired: true,
    is_suppressed: false,
    rounds: 0,
  };
  let mut sounds: WeaponSounds = WeaponSounds {
    shot: layers("shot"),
    misfired_shot: layers("misfired"),
    player: WeaponPlayerSounds {
      first_shot: layers("player first"),
      shot: layers("player shot"),
      misfired_shot: layers("player misfired"),
      ..WeaponPlayerSounds::default()
    },
    ..WeaponSounds::default()
  };
  let play = |sounds: &WeaponSounds, is_player: bool| played(sounds, misfired, is_player);

  assert_eq!(play(&sounds, true), "player misfired");
  assert_eq!(
    play(&sounds, false),
    "misfired",
    "another holder plays none of the player's own"
  );
  sounds.player.misfired_shot.clear();
  assert_eq!(play(&sounds, true), "player first");
  sounds.player.first_shot.clear();
  assert_eq!(play(&sounds, true), "player shot");
  sounds.player.shot.clear();
  assert_eq!(play(&sounds, true), "misfired");
  sounds.misfired_shot.clear();
  assert_eq!(play(&sounds, true), "shot");
  sounds.shot.clear();
  assert_eq!(play(&sounds, true), "");
}

#[test]
fn a_reload_plays_the_first_sound_there_is_for_a_jam_one_round_and_an_empty_weapon() {
  let mut sounds: WeaponSounds = WeaponSounds {
    reload: layers("both"),
    reload_one: layers("one"),
    reload_empty: layers("empty"),
    reload_jammed: layers("jammed"),
    ..WeaponSounds::default()
  };
  let reload = |sounds: &WeaponSounds, is_empty: bool, is_misfired: bool, is_single: bool| {
    let event: WeaponEventKind = WeaponEventKind::Reload {
      is_empty,
      is_misfired,
      is_single,
    };

    played(sounds, event, true)
  };

  assert_eq!(reload(&sounds, false, false, false), "both");
  assert_eq!(reload(&sounds, true, false, false), "empty");
  assert_eq!(reload(&sounds, true, false, true), "one");
  assert_eq!(reload(&sounds, false, true, true), "jammed");

  sounds.player.reload = layers("player");
  assert_eq!(reload(&sounds, true, false, false), "player");
  assert_eq!(
    reload(&sounds, false, false, true),
    "one",
    "the player's is of a whole reload"
  );

  sounds.reload_one.clear();
  assert_eq!(reload(&sounds, false, false, true), "both");
}

#[test]
fn a_weapons_sounds_say_what_they_are() {
  let mut scene: Scene = Scene::new();
  let rifle: ObjectId = scene.give(RIFLE);

  scene.load(rifle, 1, 0);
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
        is_suppressed: false,
        rounds: 0,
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
