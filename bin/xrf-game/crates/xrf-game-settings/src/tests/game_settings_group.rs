use xrf_renderer_contract::RenderGrassBender;
use xrf_setting_schema::{SettingField, SettingNumber};

use crate::game_settings_group::GameSettingsGroup;

#[test]
fn describes_a_setting_as_the_renderer_does_its_choices_spelled_as_the_console_writes_them() {
  let Some(SettingField::Number(texture_lod)) = GameSettingsGroup::describe_setting("render.texture_lod") else {
    panic!("the texture level is a number");
  };

  assert_eq!((texture_lod.min, texture_lod.max), (0.0, 4.0));
  assert!(texture_lod.is_integer);
  assert_eq!(
    GameSettingsGroup::describe_setting("view.grass.is_shadowed"),
    Some(SettingField::Flag)
  );
  assert_eq!(
    GameSettingsGroup::describe_setting("view.display_transform"),
    Some(SettingField::Choice {
      values: vec![String::from("engine"), String::from("agx"), String::from("pbr_neutral")],
    })
  );
}

#[test]
fn describes_the_game_own_groups_as_their_settings_types_do() {
  let number = |path: &str| match GameSettingsGroup::describe_setting(path) {
    Some(SettingField::Number(number)) => number,
    other => panic!("{path} is a number, not {other:?}"),
  };
  let benders: SettingNumber = number("world.grass.benders");

  assert_eq!(
    (benders.min, benders.max, benders.is_integer),
    (1.0, RenderGrassBender::LIMIT as f32, true)
  );
  assert_eq!(
    (number("audio.background").min, number("audio.background").max),
    (0.0, 1.0)
  );
  assert_eq!(number("audio.volumes.music").max, 1.0);
  assert_eq!(number("input.sensitivity").max, 0.1);
  assert_eq!(
    GameSettingsGroup::describe_setting("input.lookout_toggle"),
    Some(SettingField::Flag)
  );
  assert_eq!(
    GameSettingsGroup::describe_setting("window.mode"),
    Some(SettingField::Choice {
      values: vec![String::from("windowed"), String::from("fullscreen")],
    })
  );
}

#[test]
fn describes_nothing_a_schema_does_not_describe_as_one_setting() {
  for path in [
    "view.grass",
    "render.unknown",
    "window.width",
    "input.bindings.forward",
    "audio.volumes",
    "",
  ] {
    assert_eq!(GameSettingsGroup::describe_setting(path), None, "{path}");
  }
}
