use serde_json::Value;
use xrf_setting_schema::{SettingEntry, SettingRefusal, SettingSchema, SettingValue};

use crate::game_preset::GamePreset;
use crate::game_setting_entry::GameSettingEntry;
use crate::game_settings::GameSettings;

/// A group as a path begins with it, and each setting its type lists, by its keys from the group down.
struct ListedGroup {
  name: &'static str,
  entries: Vec<SettingEntry>,
}

fn list_groups(settings: &GameSettings) -> [ListedGroup; 7] {
  let group = |name: &'static str, entries: Vec<SettingEntry>| ListedGroup { name, entries };

  [
    group("render", settings.render.list_settings()),
    group("view", settings.view.list_settings()),
    group("upscaling", settings.upscaling.list_settings()),
    group("world", settings.world.list_settings()),
    group("window", settings.window.list_settings()),
    group("input", settings.input.list_settings()),
    group("audio", settings.audio.list_settings()),
  ]
}

fn write(
  settings: &mut GameSettings,
  group: &str,
  keys: &[&str],
  value: Option<SettingValue>,
) -> Result<(), SettingRefusal> {
  match group {
    "render" => settings.render.write_setting(keys, value),
    "view" => settings.view.write_setting(keys, value),
    "upscaling" => settings.upscaling.write_setting(keys, value),
    "world" => settings.world.write_setting(keys, value),
    "window" => settings.window.write_setting(keys, value),
    "input" => settings.input.write_setting(keys, value),
    "audio" => settings.audio.write_setting(keys, value),
    other => panic!("no group is named {other}"),
  }
}

/// The path the console and the file name a setting by: its group, then each key in snake case.
fn format_path(group: &str, keys: &[&str]) -> String {
  keys.iter().fold(String::from(group), |path, key| {
    format!("{path}.{}", GameSettings::format_snake_case(key))
  })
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

#[test]
fn lists_every_setting_the_paths_list_holding_what_the_settings_serialize() {
  let settings: GameSettings = GamePreset::Ultra.get_settings();
  let tree: Value = serde_json::to_value(&settings).unwrap();
  let mut listed: Vec<String> = Vec::new();

  for ListedGroup { name, entries } in list_groups(&settings) {
    for SettingEntry { keys, value } in entries {
      let held: &Value = keys.iter().fold(&tree[name], |node, key| &node[*key]);

      assert_eq!(format_json(value.as_ref()), *held, "{name} {keys:?}");
      listed.push(format_path(name, &keys));
    }
  }

  let paths: Vec<String> = settings.get_entries().into_iter().map(|entry| entry.path).collect();

  listed.sort();

  assert_eq!(listed, paths);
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

  for ListedGroup { name, entries } in list_groups(&target) {
    for SettingEntry { keys, value } in entries {
      let path: String = format_path(name, &keys);
      let text: &str = &texts
        .iter()
        .find(|entry| entry.path == path)
        .unwrap_or_else(|| panic!("{path} listed by the paths"))
        .value;
      let mut typed: GameSettings = start.clone();

      write(&mut typed, name, &keys, value.clone()).unwrap();
      typed.hold_to_bounds();
      write(&mut every, name, &keys, value).unwrap();

      assert_eq!(Ok(typed), start.with_setting(&path, text), "{path} = {text}");
    }
  }

  assert_eq!(every, target, "every setting written");
}

#[test]
fn sets_the_adapter_as_the_one_word_its_vendor_and_device_make() {
  let mut settings: GameSettings = GameSettings::default();
  let word: SettingValue = SettingValue::Choice(String::from("10de:2684"));

  settings.render.write_setting(&["gpu"], Some(word.clone())).unwrap();

  assert_eq!(
    settings.render.gpu.map(|gpu| [gpu.vendor, gpu.device]),
    Some([0x10de, 0x2684])
  );
  assert_eq!(settings.render.read_setting(&["gpu"]), Ok(Some(word)));
  assert_eq!(
    settings.render.write_setting(&["gpu", "vendor"], None),
    Err(SettingRefusal::PastValue {
      key: String::from("vendor"),
    }),
    "no longer two settings"
  );
}
