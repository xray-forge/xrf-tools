use xrf_renderer_contract::RenderGrassBender;
use xrf_setting_schema::{SettingField, SettingKind, SettingNumber};

use crate::game_settings_group::GameSettingsGroup;

#[test]
fn describes_a_setting_as_the_renderer_does_its_choices_spelled_as_the_console_writes_them() {
  let kind = |path: &str| GameSettingsGroup::describe_setting(path).map(|field| field.kind);
  let Some(SettingKind::Number(texture_lod)) = kind("render.texture_lod") else {
    panic!("the texture level is a number");
  };

  assert_eq!((texture_lod.min, texture_lod.max), (0.0, 4.0));
  assert!(texture_lod.is_integer);
  assert_eq!(kind("view.grass.is_shadowed"), Some(SettingKind::Flag));
  assert_eq!(
    kind("view.display_transform"),
    Some(SettingKind::Choice {
      values: vec![String::from("engine"), String::from("agx"), String::from("pbr_neutral")],
    })
  );
  assert_eq!(
    GameSettingsGroup::describe_setting("render.backend"),
    Some(SettingField {
      none: Some(String::from("the first that starts")),
      ..SettingField::from(SettingKind::Choice {
        values: vec![String::from("d3d12"), String::from("vulkan"), String::from("metal")],
      })
    }),
    "an optional choice keeps what none means"
  );
}

#[test]
fn describes_the_game_own_groups_as_their_settings_types_do() {
  let kind = |path: &str| GameSettingsGroup::describe_setting(path).map(|field| field.kind);
  let number = |path: &str| match kind(path) {
    Some(SettingKind::Number(number)) => number,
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
  assert_eq!(kind("input.lookout_toggle"), Some(SettingKind::Flag));
  assert_eq!(
    kind("window.mode"),
    Some(SettingKind::Choice {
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
