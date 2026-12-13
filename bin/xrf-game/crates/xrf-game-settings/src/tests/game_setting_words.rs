use xrf_setting_schema::{SettingField, SettingKind, SettingNode, SettingRefusal, SettingSchema, SettingValue};

use crate::game_setting_words::GameSettingWords;
use crate::game_settings::GameSettings;

/// The field at dotted `path` as the settings' schema stores it.
fn find_field(path: &str) -> SettingField {
  let keys: Vec<String> = path.split('.').map(GameSettings::format_camel_case).collect();
  let described: SettingNode = GameSettings::describe();

  described
    .find_field(keys.iter().map(String::as_str))
    .unwrap_or_else(|| panic!("{path} described"))
    .clone()
}

/// Reads `text` as the setting at `path` takes it.
fn parse(path: &str, text: &str) -> Result<Option<SettingValue>, String> {
  GameSettingWords::parse(&find_field(path), text)
}

fn choice(value: &str) -> Option<SettingValue> {
  Some(SettingValue::Choice(String::from(value)))
}

#[test]
fn reads_a_flag_as_ltx_writes_one_in_any_case() {
  for (text, is_on) in [
    ("true", true),
    ("ON", true),
    ("yes", true),
    ("1", true),
    ("Off", false),
    ("0", false),
  ] {
    assert_eq!(
      parse("view.grass.is_shadowed", text),
      Ok(Some(SettingValue::Flag(is_on))),
      "{text}"
    );
  }

  assert_eq!(
    parse("view.grass.is_shadowed", "maybe"),
    Err(String::from("'maybe' is no flag: write true or false"))
  );
}

#[test]
fn reads_a_choice_in_snake_case_or_as_stored_leaving_one_it_does_not_take_for_the_access() {
  assert_eq!(parse("view.display_transform", "pbr_neutral"), Ok(choice("pbrNeutral")));
  assert_eq!(parse("view.display_transform", "pbrNeutral"), Ok(choice("pbrNeutral")));
  assert_eq!(parse("view.display_transform", " agx "), Ok(choice("agx")), "trimmed");
  assert_eq!(parse("view.display_transform", "aces"), Ok(choice("aces")));
  assert_eq!(
    GameSettingWords::format(
      &find_field("view.display_transform").kind,
      choice("pbrNeutral").as_ref()
    ),
    "pbr_neutral"
  );
}

#[test]
fn reads_none_as_unset_only_where_the_setting_may_be_unset() {
  assert_eq!(parse("render.backend", "None"), Ok(None));
  assert_eq!(parse("render.frame_rate.limit", "none"), Ok(None));
  assert_eq!(
    parse("view.antialiasing", "none"),
    Ok(choice("none")),
    "a choice's own value where it may not be unset"
  );
  assert_eq!(
    parse("render.texture_lod", "none"),
    Err(String::from("'none' is no number"))
  );
}

#[test]
fn reads_whole_numbers_fractions_and_lists_refusing_text_that_is_none() {
  assert_eq!(parse("render.texture_lod", "3"), Ok(Some(SettingValue::Whole(3))));
  assert_eq!(
    parse("view.reflections.reach", "300.0"),
    Ok(Some(SettingValue::Fraction(300.0))),
    "a whole number as a whole-valued fraction field writes it, held by the access"
  );
  assert_eq!(
    parse("audio.volumes.music", "0.5"),
    Ok(Some(SettingValue::Fraction(0.5)))
  );
  assert_eq!(parse("audio.volumes.music", "1"), Ok(Some(SettingValue::Fraction(1.0))));
  assert_eq!(
    parse("audio.volumes.music", "NaN"),
    Err(String::from("'NaN' is no number"))
  );
  assert_eq!(
    parse("view.shadows.cascades", "12, 40,, 140 "),
    Ok(Some(SettingValue::List(vec![12.0, 40.0, 140.0])))
  );
  assert_eq!(
    parse("view.shadows.cascades", "12, far"),
    Err(String::from("'far' is no number"))
  );
}

#[test]
fn sets_a_whole_number_from_a_whole_fraction_and_refuses_one_with_a_part_after_its_point() {
  let mut settings: GameSettings = GameSettings::default();
  let keys: [&str; 2] = ["render", "textureLod"];

  settings
    .write_setting(&keys, parse("render.texture_lod", "3.0").unwrap())
    .unwrap();

  assert_eq!(settings.render.texture_lod, 3);
  assert_eq!(
    settings.write_setting(&keys, parse("render.texture_lod", "2.5").unwrap()),
    Err(SettingRefusal::NotWhole { value: 2.5 })
  );
  assert_eq!(settings.render.texture_lod, 3, "a refused value changes nothing");
}

#[test]
fn reads_and_writes_a_supplied_choice_as_its_word() {
  let field: SettingField = find_field("input.bindings.sprint_toggle");

  assert!(matches!(field.kind, SettingKind::Supplied { .. }));
  assert_eq!(GameSettingWords::parse(&field, "Left Shift"), Ok(choice("Left Shift")));
  assert_eq!(
    GameSettingWords::format(&field.kind, choice("leftShift").as_ref()),
    "leftShift",
    "never re-cased"
  );
}

#[test]
fn writes_a_fraction_in_its_shortest_text_a_whole_one_with_a_point() {
  let kind: SettingKind = find_field("audio.volumes.music").kind;
  let format = |value: f32| GameSettingWords::format(&kind, Some(&SettingValue::Fraction(value)));

  assert_eq!(format(1.0), "1.0");
  assert_eq!(format(0.7), "0.7");
  assert_eq!(format(0.00001), "0.00001");
  assert_eq!(GameSettingWords::format(&kind, None), "none");
}
