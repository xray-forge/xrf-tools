use xrf_renderer_contract::RenderSettingField;

use crate::game_settings_group::GameSettingsGroup;

#[test]
fn describes_a_setting_as_the_renderer_does_its_choices_spelled_as_the_console_writes_them() {
  let Some(RenderSettingField::Number(texture_lod)) = GameSettingsGroup::describe_setting("render.texture_lod") else {
    panic!("the texture level is a number");
  };

  assert_eq!((texture_lod.min, texture_lod.max), (0.0, 4.0));
  assert!(texture_lod.is_integer);
  assert_eq!(
    GameSettingsGroup::describe_setting("view.grass.is_shadowed"),
    Some(RenderSettingField::Flag)
  );
  assert_eq!(
    GameSettingsGroup::describe_setting("view.display_transform"),
    Some(RenderSettingField::Choice {
      values: vec![String::from("engine"), String::from("agx"), String::from("pbr_neutral")],
    })
  );
}

#[test]
fn describes_nothing_the_renderer_does_not_describe_as_one_setting() {
  for path in ["world.grass.benders", "view.grass", "render.unknown", "window.mode", ""] {
    assert_eq!(GameSettingsGroup::describe_setting(path), None, "{path}");
  }
}
