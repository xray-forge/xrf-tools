use serde_json::Value;
use xrf_setting_schema::{SettingEntry, SettingField, SettingNode, SettingRefusal, SettingSchema, SettingValue};

use crate::game_preset::GamePreset;
use crate::game_setting_entry::GameSettingEntry;
use crate::game_setting_words::GameSettingWords;
use crate::game_settings::GameSettings;

/// The path the console and the file name a setting by: each key in snake case.
fn format_path(keys: &[&str]) -> String {
  keys
    .iter()
    .map(|key| GameSettings::format_snake_case(key))
    .collect::<Vec<String>>()
    .join(".")
}

/// A value as the settings serialize it: a whole number as JSON's, a fraction widened as JSON widens an `f32`.
fn format_json(value: Option<&SettingValue>) -> Value {
  match value {
    None => Value::Null,
    Some(SettingValue::Flag(is_on)) => Value::Bool(*is_on),
    Some(SettingValue::Whole(value)) => Value::from(*value),
    Some(SettingValue::Fraction(value)) => Value::from(f64::from(*value)),
    Some(SettingValue::Choice(value)) => Value::String(value.clone()),
    Some(SettingValue::List(values)) => values.iter().map(|value| Value::from(f64::from(*value))).collect(),
  }
}

/// Finds the paths' text of the setting at `path` among `texts`.
fn find_text<'a>(texts: &'a [GameSettingEntry], path: &str) -> &'a str {
  &texts
    .iter()
    .find(|entry| entry.path == path)
    .unwrap_or_else(|| panic!("{path} listed by the paths"))
    .value
}

#[test]
fn lists_every_setting_the_paths_list_holding_what_the_settings_serialize() {
  let settings: GameSettings = GamePreset::Ultra.get_settings();
  let tree: Value = serde_json::to_value(&settings).unwrap();
  let mut listed: Vec<String> = Vec::new();

  for SettingEntry { keys, value } in settings.list_settings() {
    let held: &Value = keys.iter().fold(&tree, |node, key| &node[*key]);

    assert_eq!(format_json(value.as_ref()), *held, "{keys:?}");
    listed.push(format_path(&keys));
  }

  let paths: Vec<String> = settings.get_entries().into_iter().map(|entry| entry.path).collect();

  listed.sort();

  assert_eq!(listed, paths);
}

#[test]
fn writes_every_setting_in_the_words_the_paths_write_and_reads_them_back_as_its_value() {
  let described: SettingNode = GameSettings::describe();

  for preset in GamePreset::ALL {
    let settings: GameSettings = preset.get_settings();
    let texts: Vec<GameSettingEntry> = settings.get_entries();

    for SettingEntry { keys, value } in settings.list_settings() {
      let path: String = format_path(&keys);
      let field: &SettingField = described.find_field(keys.iter().copied()).expect("described");
      let text: String = GameSettingWords::format(&field.kind, value.as_ref());

      assert_eq!(text, find_text(&texts, &path), "{} {path}", preset.get_name());
      assert_eq!(GameSettingWords::parse(field, &text), Ok(value), "{path} = {text}");
    }
  }
}

#[test]
fn sets_every_setting_typed_as_the_paths_set_its_text() {
  let start: GameSettings = GamePreset::High.get_settings();
  let mut target: GameSettings = GamePreset::Ultra.get_settings();

  target.input.bindings.forward = Some(String::from("Up"));
  target.window.width = 1280;

  let target: GameSettings = target;
  let texts: Vec<GameSettingEntry> = target.get_entries();
  let mut every: GameSettings = start.clone();

  for SettingEntry { keys, value } in target.list_settings() {
    let path: String = format_path(&keys);
    let text: &str = find_text(&texts, &path);
    let mut typed: GameSettings = start.clone();

    typed.write_setting(&keys, value.clone()).unwrap();
    typed.hold_to_bounds();
    every.write_setting(&keys, value).unwrap();

    assert_eq!(Ok(typed), start.with_setting(&path, text), "{path} = {text}");
  }

  assert_eq!(every, target, "every setting written");
}

#[test]
fn sets_the_adapter_as_the_one_word_its_vendor_and_device_make() {
  let mut settings: GameSettings = GameSettings::default();
  let word: SettingValue = SettingValue::Choice(String::from("10de:2684"));

  settings.write_setting(&["render", "gpu"], Some(word.clone())).unwrap();

  assert_eq!(
    settings.render.gpu.map(|gpu| [gpu.vendor, gpu.device]),
    Some([0x10de, 0x2684])
  );
  assert_eq!(settings.read_setting(&["render", "gpu"]), Ok(Some(word)));
  assert_eq!(
    settings.write_setting(&["render", "gpu", "vendor"], None),
    Err(SettingRefusal::PastValue {
      key: String::from("vendor"),
    }),
    "no longer two settings"
  );
}
